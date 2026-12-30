//! Case 5: the poll of the wait for the group is one second (specification, 4.1).

use pero_contracts::Duration;
use pero_wrapper::GROUP_POLL;

/// No process is started.
#[tokio::test(flavor = "local")]
async fn case_5_the_poll_is_one_second() {
    assert_eq!(GROUP_POLL, Duration::from_secs(1));
}
