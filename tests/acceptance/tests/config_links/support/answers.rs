//! The notation of the test cases for an answer of the scan and of the lookup: `Scan(sources;
//! files; faults)`, `SRead`, `SReadText`, `SReadDenied`, `Missing`, the faults `FRead`,
//! `FReadText` and `FReadDenied`, and for the lookup `look`, `Ok(p)`, `WNotFound`,
//! `WNotAFolder`, `WRead`, `WReadText`, `WReadDenied` and `WCannotEnter`.
//!
//! Every notation has a question, `is_…`, which a reader of a swap case asks of every answer
//! and which builds no text, and most have an `expect_…`, which a fixed case calls and which
//! fails the test with what was expected and what came.
//!
//! A test names the variant that it expects and treats every other result as a failure: no
//! error enum of the crate is matched exhaustively here.

use std::io::{self, ErrorKind};

use pero_config::{ScanEntryError, ScanError, SpaceScan, WorkdirError, resolve_workdir};

use super::chain;

/// The answer of `scan_space`.
pub type Scanned = Result<SpaceScan, ScanError>;

/// The answer of `resolve_workdir`.
pub type Looked = Result<String, WorkdirError>;

// ---------------------------------------------------------------------------------------------
// The source of a `Read`
// ---------------------------------------------------------------------------------------------

/// What a case names of the source of a `Read` variant.
#[derive(Debug, Clone)]
pub enum Cause {
    /// `…Read(p, K)`: the `kind()` of the source is `K`. The text of such a source is never
    /// compared.
    Kind(ErrorKind),
    /// `…ReadText(p, text)`: the kind is `Other` and `to_string()` is exactly the text.
    Text(String),
    /// `…ReadDenied(p, text)`: the kind is `PermissionDenied` and `to_string()` is exactly
    /// the text.
    Denied(String),
}

impl Cause {
    /// The cause of `…ReadText(p, text)`.
    pub fn text(text: &str) -> Cause {
        Cause::Text(text.to_owned())
    }

    /// The cause of `…ReadDenied(p, text)`.
    pub fn denied(text: &str) -> Cause {
        Cause::Denied(text.to_owned())
    }

    /// Whether a source is what the case names.
    fn is(&self, source: &io::Error) -> bool {
        match self {
            Cause::Kind(kind) => source.kind() == *kind,
            Cause::Text(text) => source.kind() == ErrorKind::Other && source.to_string() == *text,
            Cause::Denied(text) => {
                source.kind() == ErrorKind::PermissionDenied && source.to_string() == *text
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The scan
// ---------------------------------------------------------------------------------------------

/// One file of a `Scan(…)`, written `path:size` in the test cases.
#[derive(Debug, Clone)]
struct File {
    /// `path()`.
    path: String,
    /// `stamp().size()`.
    size: u64,
    /// `source_root()`: the source whose root the path starts with.
    root: String,
}

/// `Scan(sources; files; faults)` of the test cases: what a call of `scan_space` that returns
/// `Ok(s)` must hold. `s.sources()` is exactly the list of texts; `s.files()` has exactly the
/// listed entries in this order; and `s.faults()` has exactly the listed entries in this
/// order, each a `ScanEntryError::Read` with its path and its cause.
#[derive(Debug, Clone)]
pub struct Shape {
    sources: Vec<String>,
    files: Vec<File>,
    faults: Vec<(String, Cause)>,
}

impl Shape {
    /// `Scan([S/a, S/b]; [S/a/pero/x.yaml:1, …]; [])` for a space folder `S` with the sources
    /// `a` and `b`: every source and every file is named by its path below `S`. The root of a
    /// file is the one source whose workflows folder the path lies in.
    pub fn of_sources(space: &str, sources: &[&str], files: &[(&str, u64)]) -> Shape {
        let sources: Vec<String> = sources
            .iter()
            .map(|source| format!("{space}/{source}"))
            .collect();
        let files = files
            .iter()
            .map(|(rest, size)| {
                let path = format!("{space}/{rest}");
                let mut roots = sources
                    .iter()
                    .filter(|source| path.starts_with(&format!("{source}/pero/")));
                let root = match (roots.next(), roots.next()) {
                    (Some(root), None) => root.clone(),
                    _ => panic!(
                        "the test names the file {path:?}, which does not lie in the workflows \
                         folder of exactly one of the sources {sources:?}"
                    ),
                };
                File {
                    path,
                    size: *size,
                    root,
                }
            })
            .collect();
        Shape {
            sources,
            files,
            faults: Vec::new(),
        }
    }

    /// `Scan([S]; [S/pero/w.yaml:3, …]; [])`: the space folder `S` is the one source, and
    /// every file is named by its name in the workflows folder `S/pero`.
    pub fn of_one_source(space: &str, files: &[(&str, u64)]) -> Shape {
        Shape {
            sources: vec![space.to_owned()],
            files: files
                .iter()
                .map(|(name, size)| File {
                    path: format!("{space}/pero/{name}"),
                    size: *size,
                    root: space.to_owned(),
                })
                .collect(),
            faults: Vec::new(),
        }
    }

    /// The same with these faults, each `F…(p, …)` of the test cases, in this order.
    pub fn with_faults(mut self, faults: Vec<(String, Cause)>) -> Shape {
        self.faults = faults;
        self
    }

    /// Whether a scan is exactly this.
    fn is(&self, scan: &SpaceScan) -> bool {
        scan.sources() == self.sources.as_slice()
            && scan.files().len() == self.files.len()
            && scan.files().iter().zip(&self.files).all(|(found, file)| {
                found.path() == file.path
                    && found.stamp().size() == file.size
                    && found.source_root() == file.root
            })
            && scan.faults().len() == self.faults.len()
            && scan
                .faults()
                .iter()
                .zip(&self.faults)
                .all(|(found, (path, cause))| match found {
                    ScanEntryError::Read {
                        path: found_path,
                        source,
                    } => found_path == path && found.path() == path && cause.is(source),
                    _ => false,
                })
    }
}

/// A list for a message: every entry when there are few, and otherwise the first three, how
/// many are left out, and the last one, so that a message never prints 250 files.
fn listed(entries: Vec<String>) -> String {
    if let (true, Some(last)) = (entries.len() > 30, entries.last()) {
        format!(
            "[{}, … {} more …, {last}]",
            entries[..3].join(", "),
            entries.len() - 4
        )
    } else {
        format!("[{}]", entries.join(", "))
    }
}

impl Shape {
    /// This in the notation of the test cases, for a message.
    fn text(&self) -> String {
        format!(
            "Scan({}; {}; {})",
            listed(self.sources.clone()),
            listed(
                self.files
                    .iter()
                    .map(|file| format!("{}:{}", file.path, file.size))
                    .collect()
            ),
            listed(
                self.faults
                    .iter()
                    .map(|(path, cause)| format!("Read({path}, {cause:?})"))
                    .collect()
            )
        )
    }

    /// The first thing in which a scan is not this, for a message.
    fn difference(&self, scan: &SpaceScan) -> String {
        if scan.sources() != self.sources.as_slice() {
            return "the sources".to_owned();
        }
        for (index, (found, file)) in scan.files().iter().zip(&self.files).enumerate() {
            if found.path() != file.path
                || found.stamp().size() != file.size
                || found.source_root() != file.root
            {
                return format!(
                    "the file at the index {index} is {}:{} with the root {}, and expected is \
                     {}:{} with the root {}",
                    found.path(),
                    found.stamp().size(),
                    found.source_root(),
                    file.path,
                    file.size,
                    file.root
                );
            }
        }
        if scan.files().len() != self.files.len() {
            return format!(
                "there are {} files, and expected are {}",
                scan.files().len(),
                self.files.len()
            );
        }
        for (index, (found, (path, cause))) in scan.faults().iter().zip(&self.faults).enumerate() {
            let same = match found {
                ScanEntryError::Read {
                    path: found_path,
                    source,
                } => found_path == path && found.path() == path && cause.is(source),
                _ => false,
            };
            if !same {
                return format!(
                    "the fault at the index {index} is {found:?}, and expected is Read with the \
                     path {path:?} and a source that is {cause:?}"
                );
            }
        }
        if scan.faults().len() != self.faults.len() {
            return format!(
                "there are {} faults, and expected are {}",
                scan.faults().len(),
                self.faults.len()
            );
        }
        "nothing".to_owned()
    }
}

/// An answer of the scan in the notation of the test cases, for a message: the sources, the
/// files as `path:size` and the faults, or the error with its chain. The stamps and the roots
/// are left out; `{:?}` of the answer has them.
pub fn brief(answer: &Scanned) -> String {
    match answer {
        Ok(scan) => format!(
            "Scan({}; {}; {})",
            listed(scan.sources().to_vec()),
            listed(
                scan.files()
                    .iter()
                    .map(|file| format!("{}:{}", file.path(), file.stamp().size()))
                    .collect()
            ),
            listed(
                scan.faults()
                    .iter()
                    .map(|fault| format!("{fault:?}"))
                    .collect()
            )
        ),
        Err(error) => format!("{error:?}, whose chain is {:?}", chain(error)),
    }
}

/// Whether an answer is `Scan(…)` with exactly this.
pub fn is_scan(answer: &Scanned, shape: &Shape) -> bool {
    matches!(answer, Ok(scan) if shape.is(scan))
}

/// `Scan(…)` of the test cases. Returns the scan.
pub fn expect_scan<'a>(what: &str, answer: &'a Scanned, shape: &Shape) -> &'a SpaceScan {
    match answer {
        Ok(scan) if shape.is(scan) => scan,
        Ok(scan) => panic!(
            "{what}: expected {}, got {}. The first difference: {}",
            shape.text(),
            brief(answer),
            shape.difference(scan)
        ),
        Err(_) => panic!("{what}: expected {}, got {}", shape.text(), brief(answer)),
    }
}

/// Whether an answer is `ScanError::Read` with the path `p` and this cause: `SRead(p, K)`,
/// `SReadText(p, text)` or `SReadDenied(p, text)`.
pub fn is_sread(answer: &Scanned, p: &str, cause: &Cause) -> bool {
    matches!(answer, Err(ScanError::Read { path, source }) if path == p && cause.is(source))
}

/// `SRead(p, K)`, `SReadText(p, text)` or `SReadDenied(p, text)` of the test cases.
pub fn expect_sread(what: &str, answer: &Scanned, p: &str, cause: &Cause) {
    assert!(
        is_sread(answer, p, cause),
        "{what}: expected ScanError::Read with the path {p:?} and a source that is {cause:?}, \
         got {}",
        brief(answer)
    );
}

/// `Missing(p)` of the test cases: `ScanError::Missing` with the folder `p`.
pub fn expect_missing(what: &str, answer: &Scanned, p: &str) {
    assert!(
        matches!(answer, Err(ScanError::Missing { folder }) if folder == p),
        "{what}: expected ScanError::Missing with the folder {p:?}, got {}",
        brief(answer)
    );
}

// ---------------------------------------------------------------------------------------------
// The lookup
// ---------------------------------------------------------------------------------------------

/// `look(w, roots)` of the test cases: `resolve_workdir(Some(w), &roots, None)`, where
/// `roots` is a list of texts in the order written.
pub fn look(w: &str, roots: &[String]) -> Looked {
    resolve_workdir(Some(w), roots, None)
}

/// An answer of the lookup for a message: the text, or the error with its chain.
fn looked_text(answer: &Looked) -> String {
    match answer {
        Ok(found) => format!("Ok({found:?})"),
        Err(error) => format!("{error:?}, whose chain is {:?}", chain(error)),
    }
}

/// Whether an answer is `Ok(p)`: the returned text `p`.
pub fn is_found(answer: &Looked, p: &str) -> bool {
    matches!(answer, Ok(found) if found == p)
}

/// `Ok(p)` of the test cases.
pub fn expect_found(what: &str, answer: &Looked, p: &str) {
    assert!(
        is_found(answer, p),
        "{what}: expected Ok({p:?}), got {}",
        looked_text(answer)
    );
}

/// Whether an answer is `WNotFound(w, [p, …])`: `WorkdirError::NotFound` with the working
/// directory `Some(w)` and exactly these candidates in this order.
pub fn is_wnot_found(answer: &Looked, w: &str, candidates: &[String]) -> bool {
    matches!(
        answer,
        Err(WorkdirError::NotFound { workdir, candidates: found })
            if workdir.as_deref() == Some(w) && found.as_slice() == candidates
    )
}

/// Whether an answer is `WNotAFolder(w, p)`.
pub fn is_wnot_a_folder(answer: &Looked, w: &str, p: &str) -> bool {
    matches!(
        answer,
        Err(WorkdirError::NotAFolder { workdir, path })
            if workdir.as_deref() == Some(w) && path == p
    )
}

/// Whether an answer is `WorkdirError::Read` with the working directory `Some(w)`, the path
/// `p` and this cause: `WRead(w, p, K)`, `WReadText(w, p, text)` or `WReadDenied(w, p, text)`.
pub fn is_wread(answer: &Looked, w: &str, p: &str, cause: &Cause) -> bool {
    matches!(
        answer,
        Err(WorkdirError::Read { workdir, path, source })
            if workdir.as_deref() == Some(w) && path == p && cause.is(source)
    )
}

/// `WRead(w, p, K)`, `WReadText(w, p, text)` or `WReadDenied(w, p, text)` of the test cases.
pub fn expect_wread(what: &str, answer: &Looked, w: &str, p: &str, cause: &Cause) {
    assert!(
        is_wread(answer, w, p, cause),
        "{what}: expected WorkdirError::Read with the working directory {w:?}, the path {p:?} \
         and a source that is {cause:?}, got {}",
        looked_text(answer)
    );
}

/// `WCannotEnter(w, p, K)` of the test cases: `WorkdirError::CannotEnter` with the working
/// directory `Some(w)`, the path `p` and a source of the kind `K`.
pub fn expect_wcannot_enter(what: &str, answer: &Looked, w: &str, p: &str, kind: ErrorKind) {
    assert!(
        matches!(
            answer,
            Err(WorkdirError::CannotEnter { workdir, path, source })
                if workdir.as_deref() == Some(w) && path == p && source.kind() == kind
        ),
        "{what}: expected WorkdirError::CannotEnter with the working directory {w:?}, the path \
         {p:?} and a source of the kind {kind:?}, got {}",
        looked_text(answer)
    );
}
