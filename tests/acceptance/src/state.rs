//! What a daemon wrote, found by content and not by path (H13, H14).

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pero_contracts::RunId;
use pero_contracts::state::{
    ActiveRunMarker, RunContext, RunState, StateFile, StepResult, StepState,
};

/// Every state document found below a folder.
#[derive(Debug, Clone)]
pub struct StateDocs {
    pub runs: Vec<RunState>,
    pub contexts: Vec<RunContext>,
    pub steps: Vec<StepState>,
    pub results: Vec<StepResult>,
    pub markers: Vec<ActiveRunMarker>,
}

impl StateDocs {
    /// Reads every file below `root` whose name ends with `.json` and does not start with a
    /// dot, and keeps it in the list of the first of the five types that reads it. Symbolic
    /// links are not followed, and a file that disappears during the walk is ignored.
    pub fn read(root: &Path) -> StateDocs {
        let mut docs = StateDocs {
            runs: Vec::new(),
            contexts: Vec::new(),
            steps: Vec::new(),
            results: Vec::new(),
            markers: Vec::new(),
        };
        for (path, kind) in entries_below(root) {
            let name = path.file_name().map(|name| name.to_string_lossy());
            let has_state_name =
                name.is_some_and(|name| name.ends_with(".json") && !name.starts_with('.'));
            if kind != Kind::File || !has_state_name {
                continue;
            }
            let Ok(bytes) = fs::read(&path) else {
                continue;
            };
            if let Ok(run) = RunState::from_json(&bytes) {
                docs.runs.push(run);
            } else if let Ok(context) = RunContext::from_json(&bytes) {
                docs.contexts.push(context);
            } else if let Ok(step) = StepState::from_json(&bytes) {
                docs.steps.push(step);
            } else if let Ok(result) = StepResult::from_json(&bytes) {
                docs.results.push(result);
            } else if let Ok(marker) = ActiveRunMarker::from_json(&bytes) {
                docs.markers.push(marker);
            }
        }
        docs
    }

    pub fn run(&self, run_id: &RunId) -> Option<&RunState> {
        self.runs.iter().find(|run| run.run_id == *run_id)
    }

    pub fn context(&self, run_id: &RunId) -> Option<&RunContext> {
        self.contexts
            .iter()
            .find(|context| context.run_id == *run_id)
    }

    /// `step` is the text of a step key.
    pub fn step(&self, run_id: &RunId, step: &str) -> Option<&StepState> {
        self.steps
            .iter()
            .find(|state| state.run_id == *run_id && state.step.to_string() == step)
    }

    pub fn result(&self, run_id: &RunId, step: &str, attempt: u32) -> Option<&StepResult> {
        self.results.iter().find(|result| {
            result.run_id == *run_id && result.step.to_string() == step && result.attempt == attempt
        })
    }
}

/// Every entry below `root`, by its path relative to `root` with `/` between the parts:
/// the bytes of a file, `None` for anything else. Empty when `root` does not exist.
pub fn tree(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut tree = BTreeMap::new();
    for (path, kind) in entries_below(root) {
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let name = relative
            .iter()
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let content = if kind == Kind::File {
            match fs::read(&path) {
                Ok(bytes) => Some(bytes),
                // The file was removed or replaced at this moment: it is left out.
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(error) => panic!("cannot read the file {}: {error}", path.display()),
            }
        } else {
            None
        };
        tree.insert(name, content);
    }
    tree
}

/// What an entry of a folder is. A symbolic link is `Other`, whatever it points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Folder,
    File,
    Other,
}

/// Every entry below `root` with its kind, in the order of the paths. No symbolic link is
/// followed. What cannot be listed, such as a folder that disappears during the walk or a
/// root that does not exist, is left out.
fn entries_below(root: &Path) -> Vec<(PathBuf, Kind)> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            // The type of the entry itself: `DirEntry::file_type` follows no symbolic link.
            let kind = match entry.file_type() {
                Ok(kind) if kind.is_dir() => Kind::Folder,
                Ok(kind) if kind.is_file() => Kind::File,
                _ => Kind::Other,
            };
            if kind == Kind::Folder {
                folders.push(entry.path());
            }
            found.push((entry.path(), kind));
        }
    }
    found.sort();
    found
}
