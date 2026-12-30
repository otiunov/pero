//! The table of the embedded pages (specification, E3, E5, E7 and P1). `build.rs` writes it
//! from the folder `pages`; nothing is built or read at run time.

/// One embedded file of the pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageFile {
    /// The path below the folder of the pages, with `/` between its parts: `assets/app.js`.
    pub path: &'static str,
    /// The value of its `Content-Type`.
    pub content_type: &'static str,
    /// The bytes of the file.
    pub bytes: &'static [u8],
}

// `BUILT` and `FILES`.
include!(concat!(env!("OUT_DIR"), "/pages.rs"));

/// The file that an empty path below the session key names.
const INDEX: &str = "index.html";

/// Whether the built pages are in this binary. False: `page_files` is the one page that says
/// so.
pub fn pages_built() -> bool {
    BUILT
}

/// The embedded files, sorted by `path`.
pub fn page_files() -> &'static [PageFile] {
    FILES
}

/// The file that the rest of a page path names (P1): the one whose path equals it byte for
/// byte, and `index.html` for the empty rest. Nothing is decoded and nothing is normalised.
pub(crate) fn page(rest: &str) -> Option<&'static PageFile> {
    let path = if rest.is_empty() { INDEX } else { rest };
    FILES
        .binary_search_by(|file| file.path.cmp(path))
        .ok()
        .and_then(|found| FILES.get(found))
}
