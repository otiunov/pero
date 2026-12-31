//! Cases 1 and 2: the member of the type and the constants of the step state (specification,
//! I1 and F1).

use pero_contracts::FormatVersion;
use pero_contracts::state::{Attempt, LogStopCause, StateFile, StepState};

use crate::examples::a1;

#[test]
fn case_01_an_attempt_has_the_member_log_stop() {
    // A1 is the one complete struct literal of `Attempt` of this target: it names the nine
    // members, `log_stop` among them, so this test compiles only when the type has the member
    // and no tenth one.
    let a1: Attempt = a1();
    let a0 = Attempt {
        log_stop: None,
        ..a1.clone()
    };

    // The member is an `Option<LogStopCause>`.
    let with: Option<LogStopCause> = a1.log_stop;
    let without: Option<LogStopCause> = a0.log_stop;
    assert_eq!(with, Some(LogStopCause::WriteFailed));
    assert_eq!(without, None);
    assert_ne!(a0, a1);
}

#[test]
fn case_02_the_step_state_keeps_its_format_and_its_kind() {
    assert_eq!(StepState::FORMAT, FormatVersion::V1);
    assert_eq!(StepState::KIND, "step state");
}
