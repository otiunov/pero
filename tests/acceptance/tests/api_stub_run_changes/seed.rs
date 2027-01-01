//! Case 1: the entropy of a seed (specification, CS1 to CS3, and 5.2).
//!
//! The case calls the seed alone, and `Stub::new` with `snapshot`: no command is called.

use pero_api::stub::Seed;

use crate::seeds::ch;
use crate::support::start;

#[test]
fn case_01_the_entropy_of_a_seed_is_recorded_compared_and_held_by_the_snapshot() {
    // A seed without a call has the entropy 0.
    assert!(
        Seed::new().entropy(0) == Seed::new(),
        "entropy(0) gives the seed that no call gives (CS1)"
    );
    // The entropy is compared.
    assert!(
        Seed::new().entropy(5) != Seed::new(),
        "two seeds that differ in the entropy alone are not equal (CS1)"
    );
    // A second call replaces the first.
    assert!(
        Seed::new().entropy(5).entropy(7) == Seed::new().entropy(7),
        "a second call of entropy replaces the first (CS1)"
    );
    // The same of a seed that holds spaces, users and workflows.
    assert!(
        ch().entropy(7) != ch(),
        "CH with the entropy 7 is not CH (CS1)"
    );
    assert!(ch().entropy(0) == ch(), "CH with the entropy 0 is CH (CS1)");

    // Every entropy is accepted, the largest too, and the snapshot holds it.
    let s = start(ch().entropy(u32::MAX));
    s.assert_state(&ch().entropy(u32::MAX));
    assert!(
        s.snapshot() != ch(),
        "the snapshot of a stub with the largest entropy is not CH (CS3)"
    );

    let s = start(ch());
    s.assert_state(&ch());
    assert!(
        s.snapshot() == ch().entropy(0),
        "the snapshot of a stub of CH has the entropy 0 (CS3)"
    );
}
