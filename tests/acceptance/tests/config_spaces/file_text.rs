//! Cases 32 to 34: the text of a space file is one TOML document with the nine keys of
//! section 5.2 and their TOML types, read strictly, and a file that sets nothing is valid
//! (S5, S6, S8, K3, N1, Q4, Q11).

use crate::support::{
    MAIN, assert_file, case_folder, loaded, names, require_the_zone_database, space, unknown_field,
    values,
};

#[test]
fn case_32_a_text_that_is_no_toml_document_or_has_an_unknown_key_is_refused() {
    // The text, the line, the column when the case gives one, and the key when the fault
    // is an unknown key.
    let texts: [(&str, usize, Option<usize>, Option<&str>); 7] = [
        // (a) A key without a value.
        ("parent = \n", 1, None, None),
        // (b) A key with a letter missing.
        ("timezon = \"UTC\"\n", 1, Some(1), Some("timezon")),
        // (c) A key in other letters, after two spaces.
        ("  Parent = \"a\"\n", 1, Some(3), Some("Parent")),
        // (d) A key with a hyphen.
        ("managed-by = \"api\"\n", 1, Some(1), Some("managed-by")),
        // (e) A space file has no format version.
        ("format = 1\n", 1, Some(1), Some("format")),
        // (f) A table of a later wave.
        ("[tokens]\na = \"b\"\n", 1, Some(2), Some("tokens")),
        // (g) A key that comes twice.
        ("parent = \"a\"\nparent = \"b\"\n", 2, None, None),
    ];
    for (text, line, column, key) in texts {
        let case = case_folder();
        case.space("dev", text);
        let start = key.map(unknown_field);
        assert_file(
            &format!("{text:?}"),
            case.spaces(&[]),
            &case.sf("dev"),
            line,
            column,
            start.as_deref(),
        );
    }

    // The keys of the main file that are no key of a space file.
    let lines = [
        ("spaces_root", "spaces_root = \"/a\"\n"),
        ("data_root", "data_root = \"/a\"\n"),
        ("socket", "socket = \"/a\"\n"),
        ("path", "path = \"/bin\"\n"),
        ("max_steps", "max_steps = 2\n"),
        ("keep_logs", "keep_logs = \"1d\"\n"),
        ("keep_runs", "keep_runs = \"1d\"\n"),
        ("max_size_mb", "max_size_mb = 1\n"),
        ("log_level", "log_level = \"info\"\n"),
    ];
    for (key, text) in lines {
        let case = case_folder();
        case.space("dev", text);
        assert_file(
            key,
            case.spaces(&[]),
            &case.sf("dev"),
            1,
            Some(1),
            Some(&unknown_field(key)),
        );
    }
}

#[test]
fn case_33_a_value_of_the_wrong_toml_type_is_reported_at_the_value() {
    let texts = [
        ("managed_by = 1\n", 1, 14),
        ("parent = [\"a\"]\n", 1, 10),
        ("folder = { a = 1 }\n", 1, 10),
        ("apps_root = 5\n", 1, 13),
        ("timezone = 1979-05-27\n", 1, 12),
        ("schedules_on = \"false\"\n", 1, 16),
        ("[vars]\nA = 1\n", 2, 5),
        ("[pools]\ndb = \"2\"\n", 2, 6),
        ("vars = \"x\"\n", 1, 8),
        ("[[notify.failed]]\nrun = \"a\"\ntimeout = 60\n", 3, 11),
    ];
    for (text, line, column) in texts {
        let case = case_folder();
        case.space("dev", text);
        assert_file(
            &format!("{text:?}"),
            case.spaces(&[]),
            &case.sf("dev"),
            line,
            Some(column),
            None,
        );
    }
}

#[test]
fn case_34_a_space_file_that_sets_nothing_gives_the_space_the_values_of_a_space_without_a_file() {
    require_the_zone_database();
    for text in ["", "# a comment\n\n"] {
        let case = case_folder();
        case.main(MAIN);
        case.space("solo", text);
        case.folders(&["plain"]);

        let spaces = loaded(&format!("{text:?}"), case.spaces(&[]));
        assert!(spaces.ignored().is_empty(), "{text:?}");
        assert_eq!(names(&spaces), ["plain", "solo"], "{text:?}");

        let solo = space(&spaces, "solo");
        let plain = space(&spaces, "plain");
        assert_eq!(solo.file(), Some(case.sf("solo").as_str()), "{text:?}");
        assert_eq!(plain.file(), None, "{text:?}");

        // The folder of `solo` does not exist: a space file alone makes a space.
        assert!(!case.path("spaces/solo").exists());
        assert_eq!(
            solo.folder(),
            Some(case.text("spaces/solo").as_str()),
            "{text:?}"
        );
        assert_eq!(
            plain.folder(),
            Some(case.text("spaces/plain").as_str()),
            "{text:?}"
        );

        // Every other method except `name()` returns the same for both.
        let mut expected = values(plain);
        expected.name = "solo".to_owned();
        expected.file = Some(case.sf("solo"));
        expected.folder = Some(case.text("spaces/solo"));
        assert_eq!(values(solo), expected, "{text:?}");
        assert_eq!(solo.timezone(), "Europe/Berlin", "{text:?}");
        assert_eq!(plain.timezone(), "Europe/Berlin", "{text:?}");
    }
}
