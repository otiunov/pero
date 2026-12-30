//! Cases 1 to 4: the owner and the mode of a secrets file (specification, section 4, S1 to
//! S3, S5, D8, D9, D11, T7).
//!
//! This is the one module of the target that names `SecretsError::ForeignOwner`, the variant
//! that this task adds.

use std::error::Error;
use std::fmt::Debug;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;

use pero_config::SecretsError;
use pero_contracts::SpaceName;

use crate::support::{
    Folder, ONE, as_user_0, chain_of, expect_gives, expect_open_to_others, expect_read,
    expect_the_name_a, fetch_of, file, link, me, mode_until_dropped, names_of, set_mode,
    space_name,
};

/// `ForeignOwner(x, p, o, d)` of the test cases: the variant with the space, the file and
/// the two user ids.
fn expect_foreign_owner<T: Debug>(
    what: &str,
    result: Result<T, SecretsError>,
    x: &str,
    p: &str,
    o: u32,
    d: u32,
) {
    match result {
        Err(SecretsError::ForeignOwner {
            space,
            file,
            owner,
            daemon,
        }) => assert_eq!(
            (space.as_str(), file.as_str(), owner, daemon),
            (x, p, o, d),
            "{what}: the space, the file, the owner and the user of the daemon of \
             SecretsError::ForeignOwner"
        ),
        other => panic!(
            "{what}: expected SecretsError::ForeignOwner for the space {x}, the file {p:?}, the \
             owner {o} and the daemon {d}, got {other:?}"
        ),
    }
}

/// `o` and `m` of the cases 2 and 3: the owner of `/bin/sh` and its mode `& 0o7777`, asked
/// with `std::fs::metadata`, which follows links. The case fails unless the path names a
/// regular file with a permission for others.
fn owner_and_mode_of_sh(case: u32) -> (u32, u32) {
    let about = match fs::metadata("/bin/sh") {
        Ok(about) => about,
        Err(error) => panic!("case {case} cannot run: cannot ask about /bin/sh: {error}"),
    };
    let mode = about.mode() & 0o7777;
    assert!(
        about.is_file() && mode & 0o007 != 0,
        "case {case} cannot run: /bin/sh must name a regular file with a permission for others, \
         and it names an entry of the mode {mode:04o} that is{} a regular file",
        if about.is_file() { "" } else { " not" }
    );
    (about.uid(), mode)
}

#[test]
fn case_01_foreign_owner_has_the_fields_and_the_text_of_the_specification() {
    fn is_an_error<E: Error + Send + Sync + 'static>() {}
    is_an_error::<SecretsError>();

    // The fields are a `SpaceName`, a `String` and two `u32`.
    let space: SpaceName = space_name("prod");
    let file: String = "/etc/pero/secrets/prod.env".to_owned();
    let owner: u32 = 0;
    let daemon: u32 = 501;
    let error = SecretsError::ForeignOwner {
        space,
        file,
        owner,
        daemon,
    };
    assert_eq!(
        error.to_string(),
        "the secrets file /etc/pero/secrets/prod.env of the space prod belongs to the user with \
         the id 0, not to the user with the id 501 that the daemon runs as"
    );
    assert!(
        error.source().is_none(),
        "case 1: ForeignOwner has no source, and source() is {:?}",
        error.source()
    );

    // A control character of the path is written as U+FFFD in the message, and the field
    // keeps it.
    let error = SecretsError::ForeignOwner {
        space: space_name("prod"),
        file: "/e/a\nb.env".to_owned(),
        owner: 0,
        daemon: 501,
    };
    assert_eq!(
        error.to_string(),
        "the secrets file /e/a\u{fffd}b.env of the space prod belongs to the user with the id \
         0, not to the user with the id 501 that the daemon runs as"
    );
    assert!(
        error.source().is_none(),
        "case 1: ForeignOwner has no source, and source() is {:?}",
        error.source()
    );
    match error {
        SecretsError::ForeignOwner { file, .. } => assert_eq!(
            file, "/e/a\nb.env",
            "case 1: the field still holds the line feed"
        ),
        other => panic!("case 1: the value that was built is {other:?}"),
    }
}

#[test]
fn case_02_a_file_of_another_owner_is_refused_although_the_user_can_read_it() {
    let case = Folder::case();
    case.named("prod", "/bin/sh");
    let (o, m) = owner_and_mode_of_sh(2);
    let me = me();
    if me == o {
        as_user_0(2, "the owner check: the user of the tests owns /bin/sh");
    }

    let names = case.names("prod");
    let fetched = case.fetch("prod", &["A"]);
    let without_names = case.fetch("prod", &[]);

    if me == o {
        // The owner check passes for this user, and the mode of the file is refused.
        expect_open_to_others("case 2, names", names, "prod", "/bin/sh", m);
        expect_open_to_others("case 2, fetch", fetched, "prod", "/bin/sh", m);
    } else {
        // Although the user can read the file, and before its mode is looked at.
        expect_foreign_owner("case 2, names", names, "prod", "/bin/sh", o, me);
        expect_foreign_owner("case 2, fetch", fetched, "prod", "/bin/sh", o, me);
    }
    // A call without names needs no file (132 P4).
    match without_names {
        Ok(found) => assert!(
            found.is_empty(),
            "case 2, fetch without names: expected an empty map, got {} names",
            found.len()
        ),
        Err(error) => panic!("case 2, fetch without names: expected an empty map, got {error:?}"),
    }
}

#[test]
fn case_03_the_owner_is_that_of_what_a_link_leads_to() {
    // (a) A file that the user of the tests made passes the owner check.
    let case = Folder::case();
    let p = case.at("k/prod.env");
    file(&p, ONE.as_bytes(), 0o600);
    case.named("prod", &p);
    expect_the_name_a("case 3 (a), names", case.names("prod"));
    expect_gives(
        "case 3 (a), fetch",
        case.fetch("prod", &["A"]),
        "made-up-one",
    );

    // (b) A link to a file of another owner: the owner is that of what the link leads to,
    // and the file of the error is the path of the link.
    let case = Folder::case();
    let p = case.at("k/prod.env");
    link(&p, "/bin/sh");
    case.named("prod", &p);
    let (o, m) = owner_and_mode_of_sh(3);
    let me = me();
    if me == o {
        as_user_0(3, "the owner check: the user of the tests owns /bin/sh");
    }

    let names = case.names("prod");
    if me == o {
        expect_open_to_others("case 3 (b), names", names, "prod", &p, m);
    } else {
        let text = chain_of("case 3 (b), names", &names);
        expect_foreign_owner("case 3 (b), names", names, "prod", &p, o, me);
        assert_eq!(
            text,
            format!(
                "the secrets file {p} of the space prod belongs to the user with the id {o}, not \
                 to the user with the id {me} that the daemon runs as"
            ),
            "case 3 (b): the chain of the error is this one text"
        );
    }
}

#[test]
fn case_04_a_secrets_file_that_its_owner_may_not_read_is_a_read_error() {
    let case = Folder::case();
    let p = case.at("k/prod.env");
    file(&p, ONE.as_bytes(), 0o600);
    case.named("prod", &p);
    // One provider for the whole case.
    let provider = case.provider();

    for (index, mode) in [0o044, 0o004, 0o040, 0o066].into_iter().enumerate() {
        let what = format!("case 4, the mode {mode:04o}");
        let guard = mode_until_dropped(&p, mode);
        // Whether a mode stops this user, asked of the file itself.
        let stopped = fs::read(&p).is_err();
        if !stopped && index == 0 {
            as_user_0(4, "a secrets file that its owner may not read");
        }
        let names = names_of(&provider, "prod");
        let fetched = fetch_of(&provider, "prod", &["A"]);
        // The results are kept, the mode is given back, and only then are they checked.
        drop(guard);

        if stopped {
            // Each of these modes gives a permission to the group or to others, and still no
            // mode is taken: no handle can be had (D11).
            expect_read(
                &format!("{what}, names"),
                names,
                "prod",
                &p,
                ErrorKind::PermissionDenied,
            );
            expect_read(
                &format!("{what}, fetch"),
                fetched,
                "prod",
                &p,
                ErrorKind::PermissionDenied,
            );
        } else {
            expect_open_to_others(&format!("{what}, names"), names, "prod", &p, mode);
            expect_open_to_others(&format!("{what}, fetch"), fetched, "prod", &p, mode);
        }
    }

    // The same provider answers again.
    set_mode(&p, 0o600);
    expect_the_name_a("case 4, names at the end", names_of(&provider, "prod"));
}
