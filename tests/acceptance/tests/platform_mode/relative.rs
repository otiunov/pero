//! Case 26: a relative path (specification, P6, E1, L1). It is resolved by the system from
//! the working directory of the process, which the test reads and never changes: all tests
//! of the target share it.

use std::ffi::OsString;
use std::path::PathBuf;

use pero_platform::EntryKind;

use crate::support::{at, call, expect_not, expect_ok, link, mode_of, rel, set, sock, temp};

/// Case 26: a relative path that leads from the working directory up to `/` and down to the
/// socket; the same with two more `..` than the working directory is deep, which stay at `/`;
/// and a relative path to a link, which is refused with that path in the error, byte for
/// byte.
#[test]
fn case_26_a_relative_path_is_resolved_from_the_working_directory() {
    let t = temp();
    let (s, l) = (at(&t, "s"), at(&t, "l"));
    let _listener = sock(&s);
    set(&s, 0o755);
    link(&l, &s);
    let link_mode = mode_of(&l);

    let relative = rel(26, &s);
    assert!(
        relative.is_relative(),
        "case 26: rel(t/s) is {relative:?}, which is no relative path"
    );

    let what = format!("case 26: call({relative:?}, 0o600), which is rel(t/s)");
    expect_ok(&what, call(&relative, 0o600));
    assert_eq!(mode_of(&s), 0o600, "{what}: the mode of t/s");

    // Two more `..` than the working directory is deep: one more `..` at `/` stays there.
    let mut text = OsString::from("../../");
    text.push(relative.as_os_str());
    let deeper = PathBuf::from(text);
    let what = format!("case 26: call({deeper:?}, 0o640), which is ../../ and rel(t/s)");
    expect_ok(&what, call(&deeper, 0o640));
    assert_eq!(mode_of(&s), 0o640, "{what}: the mode of t/s");

    let to_the_link = rel(26, &l);
    let what = format!("case 26: call({to_the_link:?}, 0o666), which is rel(t/l)");
    expect_not(
        &what,
        call(&to_the_link, 0o666),
        &to_the_link,
        EntryKind::Link,
    );
    assert_eq!(mode_of(&s), 0o640, "{what}: the mode of t/s");
    assert_eq!(mode_of(&l), link_mode, "{what}: the mode of the link t/l");
}
