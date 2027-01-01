//! The reserved name: case 27 (specification, N3 and A3). The statements N1, N2, N4 and N6
//! are held by frozen cases of the targets `config_spaces`, `config_access` and
//! `config_secrets`, which `test-cases.md` lists.

use pero_config::{IgnoredFolder, IgnoredReason};

use crate::support::{Case, added, load, names, none, space, sys, system};

#[test]
fn case_27_a_folder_named_system_stays_ignored_and_is_not_the_folder_of_the_system_space() {
    let case = Case::new();
    case.folders(&["system", "ops"]);
    let c = case.cfg(&[]);
    let s = load(&c);

    // Before the addition.
    assert_eq!(
        s.ignored(),
        [IgnoredFolder {
            path: case.at("spaces/system"),
            reason: IgnoredReason::Reserved,
        }]
    );
    assert_eq!(s.get(&sys()), None);

    let spaces = added(&s, &c, &none());

    assert_eq!(spaces.ignored(), s.ignored());
    assert_eq!(names(&spaces), ["ops", "system"]);
    assert_eq!(system(&spaces).folder(), None);
    assert_eq!(
        space(&spaces, "ops").folder(),
        Some(case.at("spaces/ops").as_str())
    );
}
