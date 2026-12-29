//! The interface for the run list, and the values that pass through it.

use std::collections::BTreeSet;

use pero_contracts::api::{RunListResponse, RunRef};
use pero_contracts::{SpaceName, WorkflowName};

use crate::error::{ListRunsError, UnlistedRunError};

/// How many addresses beyond one page and its look-ahead one call of `list_runs` examines.
pub const RUN_LIST_SLACK: u32 = 32;

/// Whose runs a listing covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunScope {
    /// The runs of one workflow, whether or not the workflow is still accepted.
    Workflow {
        /// The space of the workflow.
        space: SpaceName,
        /// The workflow.
        workflow: WorkflowName,
    },
    /// The runs of every workflow of these spaces. The empty set gives the empty page.
    Spaces(BTreeSet<SpaceName>),
}

/// One page of the run list is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunQuery {
    /// Whose runs.
    pub scope: RunScope,
    /// `true`: only runs that are not finished. `false`: every run.
    pub active_only: bool,
    /// Only the runs that follow this address in the order of `RunRef::list_order`.
    /// A run with this address need not exist.
    pub after: Option<RunRef>,
    /// The most runs in the page. The store takes 0 as 1 and everything above
    /// `pero_contracts::api::MAX_RUN_LIST_LIMIT` as that number.
    pub limit: u32,
}

/// One page of the run list, and what the listing met beside it.
#[derive(Debug)]
pub struct RunPage {
    /// The runs of the page and the cursor, in the type that `run_list` answers with.
    pub answer: RunListResponse,
    /// `true` when the page ended because the store had examined as many addresses as one
    /// call may, and not because the page was full or the list was over. `answer.next` then
    /// names where the page ended, and nothing says whether a run follows it.
    pub cut: bool,
    /// The addresses in the range of this page that are no run that can be listed, each with
    /// the reason, in the order of the list.
    pub unlisted: Vec<UnlistedRun>,
    /// What the listing met in the folders it listed that is not what the layout has there.
    pub foreign: ForeignEntries,
}

/// An address that the listing found and could not list.
#[derive(Debug)]
pub struct UnlistedRun {
    /// The address: read from the name of a run folder or of a marker.
    pub run: RunRef,
    /// Why no summary of it is in the page.
    pub error: UnlistedRunError,
}

/// The entries that are not what the layout has in their place.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ForeignEntries {
    /// How many of them one call met. It stops at `u32::MAX`.
    pub count: u32,
    /// The path of one of them: the least by the order of the bytes of the path.
    /// `None` exactly when `count` is 0.
    pub first: Option<String>,
}

/// The interface for the run list. A read: it needs no ownership and changes nothing.
pub trait HistoryStore {
    /// One page of the run list of the query: the runs in the order of
    /// `RunRef::list_order`, the newest first.
    ///
    /// A run that cannot be listed is not an error of the call: it is in `unlisted`.
    async fn list_runs(&self, query: &RunQuery) -> Result<RunPage, ListRunsError>;
}
