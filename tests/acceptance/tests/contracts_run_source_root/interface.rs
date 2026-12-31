//! Cases 1 and 2: the member of the type and the constants of the document (specification, I1
//! and F1).

use pero_contracts::FormatVersion;
use pero_contracts::state::{RunContext, StateFile};

use crate::examples::{c3, e1, x1, x2, x3};
use crate::values::{T3, X1_ROOT, X2_ROOT};

/// That this case compiles is its first statement: `examples::e1` is one struct literal of
/// `RunContext` that names fifteen members, the last of them `source_root: None`, and X1, C3,
/// X2 and X3 are built from it with `..`.
#[test]
fn case_01_a_run_context_has_the_public_member_source_root() {
    let e1 = e1();
    let x1 = x1();
    let c3 = c3();
    let x2 = x2();
    let x3 = x3();

    // The member is a public `Option<String>`.
    let member: &Option<String> = &e1.source_root;
    assert_eq!(*member, None);
    assert_eq!(e1.source_root, None);

    assert_eq!(X1_ROOT, "/srv/pero/spaces/team/portal");
    assert_eq!(
        x1.source_root,
        Some("/srv/pero/spaces/team/portal".to_string())
    );
    // Equality takes the member in.
    assert_ne!(x1, e1);
    let mut cleared = x1.clone();
    cleared.source_root = None;
    assert_eq!(cleared, e1);

    assert_eq!(X2_ROOT, "/home/alice/src/portal");
    assert_eq!(x2.source_root.as_deref(), Some("/home/alice/src/portal"));
    assert_eq!(c3.source_root, None);
    assert_ne!(x2, c3);

    assert_eq!(x3.source_root.as_deref(), Some(T3));
    assert_ne!(x3, x2);
}

#[test]
fn case_02_the_format_and_the_kind_of_the_run_context_stay() {
    assert_eq!(RunContext::FORMAT, FormatVersion::V1);
    assert_eq!(RunContext::KIND, "run context");
}
