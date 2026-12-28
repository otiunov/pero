//! Cases 159 and 160: no function panics, and the traits of the types (specification, G4,
//! G5).

use std::fmt::{Debug, Display};
use std::hash::Hash;

use pero_contracts::api::{
    AcceptedVersion, ApplyOutcome, CheckFinding, CheckLayer, CheckReport, CheckedCommand, Command,
    DaemonReloadRequest, DaemonReloadResponse, DaemonStatus, DaemonStatusRequest, ManagedBy,
    PauseChange, ReloadOutcome, ReloadedFile, ScheduleStatus, SecretNamesRequest,
    SecretNamesResponse, SpaceStatus, SpaceVarsRequest, SpaceVarsResponse, StepLoad,
    WorkflowApplyRequest, WorkflowApplyResponse, WorkflowCheckRequest, WorkflowDeleteRequest,
    WorkflowDeleteResponse, WorkflowDetail, WorkflowListRequest, WorkflowListResponse,
    WorkflowPauseRequest, WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowSchemaResponse,
    WorkflowShowRequest, WorkflowSummary,
};
use pero_contracts::workflow::Schedule;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::examples::{
    EX17_APPLY_FULL, EX17_CHECK_ROOT, EX17_DELETE, EX17_EMPTY, EX17_FILE, EX17_SPACE, EX17_WORKFLOW,
};
use crate::support::{aa, accepted, asys, pr, sp, ver, wf, wf2, wn};

/// `validate` of the request of `C` in this body returns, with `Ok(())`.
fn is_valid_request<C: Command + Debug>(body: &str) {
    let request: C = accepted(body);
    assert_eq!(request.validate(), Ok(()), "{}", C::NAME);
}

#[test]
fn case_159_no_function_panics_whatever_it_is_given() {
    // Documents that do not belong together: the record of `prune` in `system`, the
    // definition of `portal-export`, a text that is no workflow file, the state of another
    // workflow.
    let detail = WorkflowDetail::new(&asys(), &wf(), "\u{0}\u{202e}", Some(&pr()), false);
    assert_eq!(detail.yaml, "\u{0}\u{202e}");
    assert_eq!(detail.yaml.chars().count(), 2);
    assert_eq!(detail.summary.space, sp("system"));
    assert_eq!(detail.summary.workflow, wn("prune"));
    assert_eq!(detail.definition, wf());

    // A schedule that no daemon accepts.
    let odd = Schedule {
        cron: String::new(),
        timezone: Some("Nowhere/Land".to_string()),
        enabled: None,
    };
    let status = ScheduleStatus::new(Some(&odd), None, true);
    assert!(status.active);
    assert!(!status.paused);
    assert_eq!(status.definition, Some(odd));

    // A list with equal keys.
    let equal = WorkflowSummary::new(&aa(), &wf2(), None, true);
    let list = WorkflowListResponse::new(vec![equal.clone(); 1000]);
    assert_eq!(list.workflows.len(), 1000);
    assert!(list.workflows.iter().all(|summary| *summary == equal));

    let load = StepLoad {
        limit: 0,
        running: u32::MAX,
        waiting: u32::MAX,
    };
    let status = DaemonStatus::new("", load, vec![]);
    assert_eq!(status.version, "");
    assert_eq!(status.steps, load);
    assert!(status.spaces.is_empty());

    assert!(DaemonReloadResponse::new(vec![]).files.is_empty());

    // A version number that goes down, from the largest to 0.
    let answer = WorkflowApplyResponse::new(
        sp("sandbox"),
        wn("adhoc-report"),
        Some(ver(u32::MAX, b"", None)),
        ver(0, b"", None),
    );
    assert_eq!(answer.outcome, ApplyOutcome::Replaced);
    assert_eq!(answer.accepted.version, 0);

    // `validate` of every request of `Ex17`.
    is_valid_request::<WorkflowListRequest>(EX17_EMPTY);
    is_valid_request::<DaemonReloadRequest>(EX17_EMPTY);
    is_valid_request::<WorkflowSchemaRequest>(EX17_EMPTY);
    is_valid_request::<DaemonStatusRequest>(EX17_EMPTY);
    is_valid_request::<WorkflowListRequest>(EX17_SPACE);
    is_valid_request::<DaemonReloadRequest>(EX17_SPACE);
    is_valid_request::<SecretNamesRequest>(EX17_SPACE);
    is_valid_request::<SpaceVarsRequest>(EX17_SPACE);
    is_valid_request::<WorkflowShowRequest>(EX17_WORKFLOW);
    is_valid_request::<WorkflowPauseRequest>(EX17_WORKFLOW);
    is_valid_request::<WorkflowResumeRequest>(EX17_WORKFLOW);
    is_valid_request::<WorkflowDeleteRequest>(EX17_DELETE);
    is_valid_request::<WorkflowCheckRequest>(EX17_FILE);
    is_valid_request::<WorkflowApplyRequest>(EX17_FILE);
    is_valid_request::<WorkflowCheckRequest>(EX17_CHECK_ROOT);
    is_valid_request::<WorkflowApplyRequest>(EX17_APPLY_FULL);
}

fn shared_between_threads<T: Send + Sync + 'static>() {}
fn plain_data<T: Debug + Clone + PartialEq>() {}
fn compared_in_full<T: Eq>() {}
fn with_a_json_form<T: Serialize + DeserializeOwned + JsonSchema>() {}
fn copied_and_hashed<T: Copy + Hash>() {}
fn ordered<T: Ord>() {}
fn with_a_default<T: Default>() {}
fn shown<T: Display>() {}

/// The bounds that every struct and enum of section 5 has.
fn has_the_common_traits<T>()
where
    T: Send + Sync + 'static + Debug + Clone + PartialEq,
    T: Serialize + DeserializeOwned + JsonSchema,
{
    shared_between_threads::<T>();
    plain_data::<T>();
    with_a_json_form::<T>();
}

/// The common bounds and `Eq`.
fn has_the_traits_of_a_value<T>()
where
    T: Send + Sync + 'static + Debug + Clone + PartialEq + Eq,
    T: Serialize + DeserializeOwned + JsonSchema,
{
    has_the_common_traits::<T>();
    compared_in_full::<T>();
}

#[test]
fn case_160_the_types_have_the_traits_of_the_specification() {
    // The views and the answers.
    has_the_traits_of_a_value::<AcceptedVersion>();
    has_the_traits_of_a_value::<PauseChange>();
    has_the_traits_of_a_value::<ScheduleStatus>();
    has_the_traits_of_a_value::<WorkflowSummary>();
    has_the_traits_of_a_value::<WorkflowDetail>();
    has_the_traits_of_a_value::<WorkflowListResponse>();
    has_the_traits_of_a_value::<CheckFinding>();
    has_the_traits_of_a_value::<CheckedCommand>();
    has_the_traits_of_a_value::<CheckReport>();
    has_the_traits_of_a_value::<WorkflowApplyResponse>();
    has_the_traits_of_a_value::<WorkflowDeleteResponse>();
    has_the_traits_of_a_value::<StepLoad>();
    has_the_traits_of_a_value::<SpaceStatus>();
    has_the_traits_of_a_value::<DaemonStatus>();
    has_the_traits_of_a_value::<ReloadedFile>();
    has_the_traits_of_a_value::<DaemonReloadResponse>();
    has_the_traits_of_a_value::<SecretNamesResponse>();
    has_the_traits_of_a_value::<SpaceVarsResponse>();

    // `schemars::Schema` has no `Eq`, so the answer that holds one has none either.
    has_the_common_traits::<WorkflowSchemaResponse>();

    // The requests.
    has_the_traits_of_a_value::<WorkflowListRequest>();
    has_the_traits_of_a_value::<WorkflowShowRequest>();
    has_the_traits_of_a_value::<WorkflowSchemaRequest>();
    has_the_traits_of_a_value::<WorkflowCheckRequest>();
    has_the_traits_of_a_value::<WorkflowApplyRequest>();
    has_the_traits_of_a_value::<WorkflowDeleteRequest>();
    has_the_traits_of_a_value::<WorkflowPauseRequest>();
    has_the_traits_of_a_value::<WorkflowResumeRequest>();
    has_the_traits_of_a_value::<DaemonStatusRequest>();
    has_the_traits_of_a_value::<DaemonReloadRequest>();
    has_the_traits_of_a_value::<SecretNamesRequest>();
    has_the_traits_of_a_value::<SpaceVarsRequest>();

    // The four enums.
    has_the_traits_of_a_value::<CheckLayer>();
    has_the_traits_of_a_value::<ApplyOutcome>();
    has_the_traits_of_a_value::<ManagedBy>();
    has_the_traits_of_a_value::<ReloadOutcome>();

    copied_and_hashed::<CheckLayer>();
    copied_and_hashed::<ApplyOutcome>();
    copied_and_hashed::<ManagedBy>();
    copied_and_hashed::<ReloadOutcome>();
    copied_and_hashed::<StepLoad>();

    ordered::<CheckLayer>();

    with_a_default::<WorkflowListRequest>();
    with_a_default::<WorkflowSchemaRequest>();
    with_a_default::<DaemonStatusRequest>();
    with_a_default::<DaemonReloadRequest>();

    shown::<CheckLayer>();
    shown::<ApplyOutcome>();
    shown::<ManagedBy>();
    shown::<ReloadOutcome>();
    shown::<CheckFinding>();

    // The two defaults with a member name no space.
    assert_eq!(WorkflowListRequest::default().space, None);
    assert_eq!(DaemonReloadRequest::default().space, None);
    assert_eq!(WorkflowSchemaRequest::default(), WorkflowSchemaRequest {});
    assert_eq!(DaemonStatusRequest::default(), DaemonStatusRequest {});
}
