//! Case 21: the mode (specification, B1, M1). A mode with any bit outside `0o777` is refused
//! before the system is asked, so the answer is the same whatever the path names.

use crate::support::{at, call, expect_mode, link, mode_of, set, sock, temp};

/// Case 21: every mode with a bit beyond the nine permission bits, among them the three bits
/// above, a file type, two modes written without the `0o`, and the largest number. The answer
/// is `Mode` with the path and the mode as they were given, for a socket, for a path that
/// names nothing and for a link alike, and nothing is changed.
#[test]
fn case_21_a_mode_beyond_the_nine_bits_is_refused_before_the_system_is_asked() {
    let t = temp();
    let (s, nothing, ls) = (at(&t, "s"), at(&t, "nothing"), at(&t, "ls"));
    let _listener = sock(&s);
    set(&s, 0o755);
    link(&ls, &s);
    let link_mode = mode_of(&ls);

    let modes: [u32; 11] = [
        0o1000,
        0o2000,
        0o4000,
        0o1666,
        0o7777,
        0o10000,
        0o100600,
        0o140600,
        600,
        666,
        u32::MAX,
    ];
    let paths = [("t/s", &s), ("t/nothing", &nothing), ("t/ls", &ls)];
    for mode in modes {
        for (name, path) in paths {
            let what = format!("case 21: call({name}, {mode:#o})");
            expect_mode(&what, call(path, mode), path, mode);
        }
        assert_eq!(
            mode_of(&s),
            0o755,
            "case 21: the mode of the socket t/s after the mode {mode:#o}"
        );
        assert_eq!(
            mode_of(&ls),
            link_mode,
            "case 21: the mode of the link t/ls after the mode {mode:#o}"
        );
    }
}
