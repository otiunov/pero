//! Cases 5 and 59: the system and the host name, each compared with what `uname` prints
//! (specification, O1 and HN1).

use pero_platform::{Platform, host_name};

use crate::support::run;

#[test]
fn case_05_the_platform_is_the_system_that_uname_names() {
    let printed = run("uname", &["-s"]);
    let expected = match printed.as_deref() {
        Some("Linux") => Platform::Linux,
        Some("Darwin") => Platform::Macos,
        other => panic!("`uname -s` gave {other:?}, expected Linux or Darwin"),
    };

    assert_eq!(Platform::current(), expected);
}

#[test]
fn case_59_the_host_name_is_what_uname_prints() {
    let printed = run("uname", &["-n"]);

    let name = match host_name() {
        Ok(name) => name,
        Err(error) => panic!("host_name() failed: {error}"),
    };

    assert!(!name.is_empty());
    assert_eq!(Some(name), printed);
}
