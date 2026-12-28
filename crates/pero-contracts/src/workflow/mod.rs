//! Workflow YAML types and the workflow schema. Owned by task 011-contracts-workflow.
//!
//! A workflow file, format 1, is read into [`Workflow`] with `serde-saphyr`; reading is the
//! validation of what one value looks like. The types hold what the file says and fill in no
//! default: the functions on [`Workflow`] and [`Schedule`] say what an absent field means.
//! [`LATER_FIELDS`] names the fields of later waves, which are rejected as unknown fields,
//! and [`workflow_schema`] gives the JSON Schema generated from the same types.
//!
//! Every item is reached as `pero_contracts::workflow::<Name>`; the submodules are private.

mod definition;
mod later;
mod names;
mod params;
mod schema;

pub use definition::{
    Concurrency, DEFAULT_GRACE, Defaults, Hook, Notify, NotifyMode, OnOverlap, ResultCheck,
    Retries, Schedule, Step, StepSettings, WORKFLOW_FORMAT, Workflow,
};
pub use later::{LATER_FIELDS, LaterField, LaterPlace, later_field};
pub use names::{EnvNameError, ParamName, ParamNameError, PoolName, SecretName, VarName};
pub use params::{ParamDef, ParamType, ParamValue, ParamValueError};
pub use schema::workflow_schema;
