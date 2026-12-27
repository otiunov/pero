//! Case 1: the names that the crate root exports (specification, section 4, K4).

use std::any::type_name;

use pero_contracts::ids::MAX_NAME_LEN;
use pero_contracts::{
    Clock, ContentHash, ContentHashError, Duration, DurationError, FormatVersion,
    FormatVersionError, Interval, IntervalError, ManualClock, NameError, RunId, RunIdError,
    SharedClock, Sleep, SpaceName, StepId, Timestamp, TimestampError, WorkflowName, check_name,
};
#[allow(
    unused_imports,
    reason = "the three modules are placeholders without items: the import shows that they exist"
)]
use pero_contracts::{api, state, workflow};

#[test]
fn case_01_the_crate_root_exports_the_base_types_and_the_modules() {
    let types = [
        type_name::<dyn Clock>(),
        type_name::<ManualClock>(),
        type_name::<SharedClock>(),
        type_name::<Sleep>(),
        type_name::<FormatVersion>(),
        type_name::<FormatVersionError>(),
        type_name::<ContentHash>(),
        type_name::<ContentHashError>(),
        type_name::<NameError>(),
        type_name::<RunId>(),
        type_name::<RunIdError>(),
        type_name::<SpaceName>(),
        type_name::<StepId>(),
        type_name::<WorkflowName>(),
        type_name::<Duration>(),
        type_name::<DurationError>(),
        type_name::<Interval>(),
        type_name::<IntervalError>(),
        type_name::<Timestamp>(),
        type_name::<TimestampError>(),
    ];
    assert!(types.iter().all(|name| !name.is_empty()));

    let check: fn(&'static str, &str) -> Result<(), NameError> = check_name;
    assert_eq!(check("workflow name", "portal-export"), Ok(()));

    let longest: usize = MAX_NAME_LEN;
    assert_eq!(longest, 64);
}
