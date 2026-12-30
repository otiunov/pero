//! The checks of the data root: cases 84 and 114, and the checks over folders of a
//! `TempDir`. Nothing here removes or writes through the product: the checks only look.

use std::cell::RefCell;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use pero_config::{Config, ConfigError, Environment, ValueError};

use crate::RootError;
use crate::prune::root::{Looks, Seen, SystemLooks, check, check_text};

/// The user of the folders of a table.
const USER: u32 = 501;

/// A folder of the table, of `USER`, with a device number and a file number.
fn folder(device: u64, file: u64) -> io::Result<Seen> {
    Ok(Seen {
        device,
        file,
        owner: USER,
        folder: true,
    })
}

/// A refusal of the table.
fn refusal(kind: io::ErrorKind) -> io::Result<Seen> {
    Err(io::Error::new(kind, "refused by the table of the test"))
}

/// The looks of a test: a table from a path to an answer of the system. A path that the
/// table does not name is not there. Every look is recorded.
struct Table {
    answers: Vec<(&'static str, io::Result<Seen>)>,
    canonical: Vec<(&'static str, Result<&'static str, io::ErrorKind>)>,
    looks: RefCell<Vec<String>>,
}

impl Table {
    fn new(
        answers: Vec<(&'static str, io::Result<Seen>)>,
        canonical: Vec<(&'static str, Result<&'static str, io::ErrorKind>)>,
    ) -> Table {
        Table {
            answers,
            canonical,
            looks: RefCell::new(Vec::new()),
        }
    }

    /// The looks that were made, in their order: `look <path>` and `canonical <path>`.
    fn looks(&self) -> Vec<String> {
        self.looks.borrow().clone()
    }
}

impl Looks for Table {
    fn metadata(&self, path: &Path) -> io::Result<Seen> {
        let text = path.to_str().unwrap();
        self.looks.borrow_mut().push(format!("look {text}"));
        // The text decides, not the parts of the path: a table tells `/a` from `/a/`.
        match self.answers.iter().find(|(known, _)| *known == text) {
            Some((_, Ok(seen))) => Ok(*seen),
            Some((_, Err(error))) => Err(io::Error::new(error.kind(), "refused by the table")),
            None => refusal(io::ErrorKind::NotFound),
        }
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        let text = path.to_str().unwrap();
        self.looks.borrow_mut().push(format!("canonical {text}"));
        match self.canonical.iter().find(|(known, _)| *known == text) {
            Some((_, Ok(canonical))) => Ok(PathBuf::from(canonical)),
            Some((_, Err(kind))) => Err(io::Error::new(*kind, "refused by the table")),
            None => Err(io::Error::new(io::ErrorKind::NotFound, "not in the table")),
        }
    }
}

/// The file system of most variants: `/`, `/home` and `/home/u`, each a folder of its own.
fn usual(mut more: Vec<(&'static str, io::Result<Seen>)>) -> Table {
    let mut answers = vec![
        ("/", folder(1, 2)),
        ("/home", folder(1, 5)),
        ("/home/u", folder(1, 10)),
    ];
    answers.append(&mut more);
    Table::new(answers, vec![("/home/u", Ok("/home/u"))])
}

fn is_home_folder(result: &Result<(), RootError>, path: &str, home: &str) -> bool {
    matches!(result, Err(RootError::HomeFolder { path: p, home: h }) if p == path && h == home)
}

fn inspected(result: &Result<(), RootError>) -> Option<(String, io::ErrorKind)> {
    match result {
        Err(RootError::Inspect { path, source }) => Some((path.clone(), source.kind())),
        _ => None,
    }
}

// Case 114 (a): a second spelling of the home folder, which no text shows.
#[test]
fn case_114_a_a_data_root_with_the_identity_of_the_home_folder_is_the_home_folder() {
    let table = usual(vec![("/alias/home", folder(1, 10))]);
    let result = check("/alias/home", Some("/home/u"), USER, &table);
    assert!(
        is_home_folder(&result, "/alias/home", "/home/u"),
        "{result:?}"
    );
    assert_eq!(
        table.looks(),
        [
            "look /alias/home",
            "look /",
            "canonical /home/u",
            "look /home/u"
        ]
    );
}

// Case 114 (b): a second spelling of a folder above the home folder.
#[test]
fn case_114_b_a_data_root_with_the_identity_of_a_folder_above_the_home_folder_is_refused() {
    let table = usual(vec![("/alias", folder(1, 5))]);
    let result = check("/alias", Some("/home/u"), USER, &table);
    assert!(is_home_folder(&result, "/alias", "/home/u"), "{result:?}");
    assert_eq!(
        table.looks(),
        [
            "look /alias",
            "look /",
            "canonical /home/u",
            "look /home/u",
            "look /home"
        ]
    );
}

// Case 114 (c): the home folder lies below the data root under its own names.
#[test]
fn case_114_c_a_home_folder_below_the_data_root_under_its_own_names_is_refused() {
    let table = usual(vec![("/mnt", folder(1, 7)), ("/mnt/home/u", folder(1, 10))]);
    let result = check("/mnt", Some("/home/u"), USER, &table);
    assert!(is_home_folder(&result, "/mnt", "/home/u"), "{result:?}");
    assert_eq!(
        table.looks(),
        [
            "look /mnt",
            "look /",
            "canonical /home/u",
            "look /home/u",
            "look /home",
            "look /mnt/u",
            "look /mnt/home/u"
        ]
    );
}

// Case 114 (d): a second name of the root of the file system that is no link.
#[test]
fn case_114_d_a_data_root_with_the_identity_of_the_root_of_the_file_system_is_refused() {
    for home in [Some("/home/u"), None] {
        let table = usual(vec![("/alias", folder(1, 2))]);
        let result = check("/alias", home, USER, &table);
        assert!(
            matches!(&result, Err(RootError::FileSystemRoot { path }) if path == "/alias"),
            "{result:?}"
        );
        assert_eq!(table.looks(), ["look /alias", "look /"]);
    }
}

// Case 114 (e): one of the two numbers alone is no identity.
#[test]
fn case_114_e_the_device_number_alone_and_the_file_number_alone_are_no_identity() {
    // The device of the home folder and another file number; then the file numbers of the
    // home folder, of the folder above it and of `/` on another device.
    for (device, file) in [(1, 77), (9, 10), (9, 5), (9, 2)] {
        let table = usual(vec![("/data", folder(device, file))]);
        let result = check("/data", Some("/home/u"), USER, &table);
        assert!(result.is_ok(), "{device} {file}: {result:?}");
        assert_eq!(
            table.looks(),
            [
                "look /data",
                "look /",
                "canonical /home/u",
                "look /home/u",
                "look /home",
                "look /data/u",
                "look /data/home/u"
            ]
        );
    }
}

// Case 114 (f): a look that is refused refuses the cleanup, but for a tail that is not there.
#[test]
fn case_114_f_a_refused_look_refuses_the_cleanup() {
    // The look at `/`.
    let table = Table::new(
        vec![
            ("/data", folder(1, 7)),
            ("/", refusal(io::ErrorKind::PermissionDenied)),
        ],
        vec![("/home/u", Ok("/home/u"))],
    );
    let result = check("/data", Some("/home/u"), USER, &table);
    assert_eq!(
        inspected(&result),
        Some(("/".to_owned(), io::ErrorKind::PermissionDenied)),
        "{result:?}"
    );
    assert_eq!(table.looks(), ["look /data", "look /"]);

    // The look at a folder above the home folder.
    let table = Table::new(
        vec![
            ("/data", folder(1, 7)),
            ("/", folder(1, 2)),
            ("/home/u", folder(1, 10)),
            ("/home", refusal(io::ErrorKind::PermissionDenied)),
        ],
        vec![("/home/u", Ok("/home/u"))],
    );
    let result = check("/data", Some("/home/u"), USER, &table);
    assert_eq!(
        inspected(&result),
        Some(("/home".to_owned(), io::ErrorKind::PermissionDenied)),
        "{result:?}"
    );
    assert_eq!(
        table.looks(),
        [
            "look /data",
            "look /",
            "canonical /home/u",
            "look /home/u",
            "look /home"
        ]
    );

    // A tail that is not there, by both kinds of the answer: the next tail is tried.
    for kind in [io::ErrorKind::NotFound, io::ErrorKind::NotADirectory] {
        let table = usual(vec![("/data", folder(1, 7)), ("/data/u", refusal(kind))]);
        let result = check("/data", Some("/home/u"), USER, &table);
        assert!(result.is_ok(), "{kind:?}: {result:?}");
        assert_eq!(
            table.looks()[5..],
            ["look /data/u", "look /data/home/u"],
            "{kind:?}"
        );
    }

    // A tail that cannot be looked at.
    let table = usual(vec![
        ("/data", folder(1, 7)),
        ("/data/u", refusal(io::ErrorKind::PermissionDenied)),
    ]);
    let result = check("/data", Some("/home/u"), USER, &table);
    assert_eq!(
        inspected(&result),
        Some(("/data/u".to_owned(), io::ErrorKind::PermissionDenied)),
        "{result:?}"
    );
    assert_eq!(table.looks().last().unwrap(), "look /data/u");
    assert_eq!(table.looks().len(), 6);
}

// Case 114 (g): a home folder that is not there is no home folder; one that cannot be
// resolved refuses.
#[test]
fn case_114_g_the_canonical_path_of_the_home_folder() {
    let table = Table::new(
        vec![("/data", folder(1, 7)), ("/", folder(1, 2))],
        vec![("/home/u", Err(io::ErrorKind::NotFound))],
    );
    let result = check("/data", Some("/home/u"), USER, &table);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(table.looks(), ["look /data", "look /", "canonical /home/u"]);

    let table = Table::new(
        vec![("/data", folder(1, 7)), ("/", folder(1, 2))],
        vec![("/home/u", Err(io::ErrorKind::PermissionDenied))],
    );
    let result = check("/data", Some("/home/u"), USER, &table);
    assert_eq!(
        inspected(&result),
        Some(("/home/u".to_owned(), io::ErrorKind::PermissionDenied)),
        "{result:?}"
    );
    assert_eq!(table.looks(), ["look /data", "look /", "canonical /home/u"]);
}

// OR11: a path that comes up twice is looked at once. The home folder is a link that leads
// below the data root, so the data root is a folder above the canonical home folder.
#[test]
fn a_path_is_looked_at_once_also_when_the_canonical_home_folder_lies_below_the_data_root() {
    let table = Table::new(
        vec![
            ("/data", folder(1, 7)),
            ("/", folder(1, 2)),
            ("/data/u", folder(1, 10)),
        ],
        vec![("/link", Ok("/data/u"))],
    );
    let result = check("/data", Some("/link"), USER, &table);
    assert!(is_home_folder(&result, "/data", "/link"), "{result:?}");
    assert_eq!(
        table.looks(),
        ["look /data", "look /", "canonical /link", "look /data/u"]
    );
}

// OR2 and OR3 look at nothing, and OR1 to OR3 stand in this order.
#[test]
fn the_checks_of_the_text_look_at_nothing() {
    // The only real path that a test names as a data root is `/`, where its refusal is
    // expected, and never for the user root. The table has no entry: nothing is looked at.
    assert_ne!(
        pero_platform::current_uid(),
        0,
        "this test never runs as the user root"
    );
    let none = || Table::new(Vec::new(), Vec::new());

    for text in ["/", "//", "/.", "/./", "/./."] {
        let table = none();
        let result = check(text, Some("/home/u"), USER, &table);
        assert!(
            matches!(&result, Err(RootError::FileSystemRoot { path }) if path == text),
            "{text:?}: {result:?}"
        );
        assert!(table.looks().is_empty(), "{text:?}");
    }

    for (root, home) in [
        ("/home/u", "/home/u"),
        ("/home/u", "/home/u/"),
        ("/home", "/home/u"),
        ("/home/", "/home/u/./"),
        ("/home/./u", "/home/u"),
    ] {
        let table = none();
        let result = check(root, Some(home), USER, &table);
        assert!(is_home_folder(&result, root, home), "{root:?}: {result:?}");
        assert!(table.looks().is_empty(), "{root:?}");
    }

    let table = none();
    assert!(matches!(
        check("", Some("/home/u"), USER, &table),
        Err(RootError::Empty)
    ));
    assert!(matches!(
        check("relative", Some("/home/u"), USER, &table),
        Err(RootError::NotAbsolute { .. })
    ));
    assert!(matches!(
        check("/home/..", Some("/home/u"), USER, &table),
        Err(RootError::ParentComponent { .. })
    ));
    assert!(table.looks().is_empty());
}

// OR3: a home text that is empty or no absolute path is no home folder, and no look is made
// for it. OR4 and OR7 with a table.
#[test]
fn what_is_no_home_folder_what_is_no_folder_and_who_is_no_owner() {
    for home in [None, Some(""), Some("home/u"), Some("~")] {
        let table = usual(vec![("/data", folder(1, 7))]);
        assert!(check("/data", home, USER, &table).is_ok(), "{home:?}");
        assert_eq!(table.looks(), ["look /data", "look /"], "{home:?}");
    }

    let table = usual(Vec::new());
    assert!(matches!(
        check("/data", None, USER, &table),
        Err(RootError::Missing { path }) if path == "/data"
    ));
    assert_eq!(table.looks(), ["look /data"]);

    let table = usual(vec![("/data", refusal(io::ErrorKind::NotADirectory))]);
    let result = check("/data", None, USER, &table);
    assert_eq!(
        inspected(&result),
        Some(("/data".to_owned(), io::ErrorKind::NotADirectory))
    );
    assert_eq!(table.looks(), ["look /data"]);

    let file = Seen {
        device: 1,
        file: 7,
        owner: USER,
        folder: false,
    };
    let table = usual(vec![("/data", Ok(file))]);
    assert!(matches!(
        check("/data", None, USER, &table),
        Err(RootError::NotAFolder { path }) if path == "/data"
    ));
    assert_eq!(table.looks(), ["look /data"]);

    // The owner is asked last: the home folder is found before it.
    let table = usual(vec![("/data", folder(1, 7))]);
    assert!(matches!(
        check("/data", Some("/home/u"), USER + 1, &table),
        Err(RootError::NotOwner { path, owner, user })
            if path == "/data" && owner == USER && user == USER + 1
    ));
    assert_eq!(table.looks().len(), 7);
    let table = usual(vec![("/alias", folder(1, 10))]);
    let result = check("/alias", Some("/home/u"), USER + 1, &table);
    assert!(is_home_folder(&result, "/alias", "/home/u"), "{result:?}");
}

// Case 84: the check of the text refuses exactly what the configuration refuses for a path,
// with the same kind.
#[test]
fn case_84_the_text_of_a_data_root_follows_the_rules_of_the_configuration_for_a_path() {
    let texts = [
        "/",
        "/data",
        "/data/",
        "data",
        "./data",
        "/a/../b",
        "/a/..b",
        "/a/b..",
        "/..",
        "/a\tb",
        "/a\u{85}b",
        "/a b",
        "/ä/ö",
        "//a",
        "/a//b",
        "/.",
    ];
    let mut refused = 0;
    for text in texts {
        let environment = Environment::new([
            ("PERO_DAEMON_SPACES_ROOT", "/srv/pero/spaces"),
            ("PERO_DAEMON_APPS_ROOT", "/srv/pero/apps"),
            ("PERO_DAEMON_DATA_ROOT", text),
        ]);
        let of_the_load = match Config::load(None, &environment) {
            Ok(config) => {
                assert_eq!(config.data_root(), text);
                "accepted"
            }
            Err(ConfigError::Value { source, .. }) => match source {
                ValueError::ControlCharacter { .. } => "ControlCharacter",
                ValueError::NotAbsolute { .. } => "NotAbsolute",
                ValueError::ParentComponent { .. } => "ParentComponent",
                other => panic!("{text:?}: the load refused with {other:?}"),
            },
            // The data root holds the other roots: a refusal of the load that is no
            // `ValueError`, so the text itself passed the rules for a path.
            Err(ConfigError::Overlap { data_root, .. }) => {
                assert_eq!(data_root, text);
                "accepted"
            }
            Err(other) => panic!("{text:?}: the load failed with {other:?}"),
        };
        let of_the_check = match check_text(text) {
            Ok(()) => "accepted",
            Err(RootError::ControlCharacter { path }) if path == text => "ControlCharacter",
            Err(RootError::NotAbsolute { path }) if path == text => "NotAbsolute",
            Err(RootError::ParentComponent { path }) if path == text => "ParentComponent",
            Err(other) => panic!("{text:?}: the check refused with {other:?}"),
        };
        assert_eq!(of_the_check, of_the_load, "{text:?}");
        if of_the_check != "accepted" {
            refused += 1;
        }
    }
    // The list holds texts of both kinds.
    assert_eq!(refused, 6);
    assert!(matches!(check_text(""), Err(RootError::Empty)));
}

/// The owner of a folder of the test, which is the effective user of the test.
fn owner_of(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().uid()
}

// The looks of the system, over folders of the test's own `TempDir`. The checks only look.
#[test]
fn the_looks_of_the_system_compare_folders_of_a_temporary_folder_by_what_they_are() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let user = owner_of(&top);
    let text = |path: &Path| path.to_str().unwrap().to_owned();

    let data = top.join("data");
    let home = top.join("home");
    std::fs::create_dir(&data).unwrap();
    std::fs::create_dir(&home).unwrap();
    std::fs::write(top.join("file"), b"x").unwrap();
    std::os::unix::fs::symlink(&home, top.join("to-home")).unwrap();
    std::os::unix::fs::symlink(&data, top.join("to-data")).unwrap();
    std::os::unix::fs::symlink(top.join("nowhere"), top.join("dangling")).unwrap();

    // A data root beside the home folder, below it, and behind a link passes.
    assert!(check(&text(&data), Some(&text(&home)), user, &SystemLooks).is_ok());
    assert!(check(&text(&data), Some(&text(&top)), user, &SystemLooks).is_ok());
    assert!(
        check(
            &text(&top.join("to-data")),
            Some(&text(&home)),
            user,
            &SystemLooks
        )
        .is_ok()
    );
    assert!(
        check(
            &text(&data),
            Some(&text(&top.join("ghost"))),
            user,
            &SystemLooks
        )
        .is_ok()
    );

    // A link to the home folder, and a home folder given as a link to the data root.
    let link = text(&top.join("to-home"));
    let result = check(&link, Some(&text(&home)), user, &SystemLooks);
    assert!(is_home_folder(&result, &link, &text(&home)), "{result:?}");
    let result = check(&text(&home), Some(&link), user, &SystemLooks);
    assert!(is_home_folder(&result, &text(&home), &link), "{result:?}");

    // The home folder below the data root under its own names: `data/<tail>` leads to it.
    let tail: PathBuf = home.components().skip(1).collect();
    let below = data.join(&tail);
    std::fs::create_dir_all(below.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&home, &below).unwrap();
    let result = check(&text(&data), Some(&text(&home)), user, &SystemLooks);
    assert!(
        is_home_folder(&result, &text(&data), &text(&home)),
        "{result:?}"
    );

    // What is missing, what is no folder, what cannot be looked at, and another user.
    assert!(matches!(
        check(&text(&top.join("absent")), None, user, &SystemLooks),
        Err(RootError::Missing { .. })
    ));
    assert!(matches!(
        check(&text(&top.join("dangling")), None, user, &SystemLooks),
        Err(RootError::Missing { .. })
    ));
    assert!(matches!(
        check(&text(&top.join("file")), None, user, &SystemLooks),
        Err(RootError::NotAFolder { .. })
    ));
    let through = text(&top.join("file").join("data"));
    let result = check(&through, None, user, &SystemLooks);
    assert_eq!(inspected(&result).map(|(path, _)| path), Some(through));
    assert!(matches!(
        check(&text(&data), None, user + 1, &SystemLooks),
        Err(RootError::NotOwner { owner, user: asked, .. }) if owner == user && asked == user + 1
    ));
}
