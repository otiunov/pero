//! Cases 20 to 36: the key `access` of a space file. What is accepted (S2, S8 to S10, N1, N3
//! to N5, R4, D8, D9, D11), what the reader refuses (S3, M1, S11, D20), which values are
//! refused and in which order (S4 to S7, S12, N2, D6), and the chains of the errors
//! (section 5.4, G2).
//!
//! A text of a file is given by its lines, as raw strings: a quote and a backslash are in
//! the file as they stand here, so `r#""a\nb" = "reader""#` gives the file a key with a
//! backslash and the letter n, which TOML reads as a line feed.

use std::fmt::Debug;

use pero_config::{ConfigError, Space, Spaces, ValueError};
use pero_contracts::api::ManagedBy;

use crate::support::{
    At, MEMBER, PROD, READER, TEAM, access_of, admin_level, assert_file, assert_value, case_folder,
    chain, control, empty, g, has_control, in_file, lines, loaded, map, names, no_level, refused,
    space, space_name, team_access, u, unknown_field, write,
};

#[test]
fn case_20_every_form_of_toml_gives_the_same_access() {
    let texts = [
        TEAM.to_owned(),
        lines(&[concat!(
            r#"access = { users = { alice = "member", "bob@corp.example" = "reader" }, "#,
            r#"groups = { eng = "reader", 'CORP\data leads' = "member" } }"#
        )]),
        lines(&[
            r#"access.users.alice = "member""#,
            r#"access.users."bob@corp.example" = "reader""#,
            r#"access.groups.eng = "reader""#,
            r#"access.groups.'CORP\data leads' = "member""#,
        ]),
        lines(&[
            r#"timezone = "UTC""#,
            "",
            "[access.groups]",
            r#""CORP\\data leads" = 'member'"#,
            r#"eng = "reader""#,
            "",
            "[vars]",
            r#"A = "b""#,
            "",
            "[access.users]",
            r#""bob@corp.example" = "reader""#,
            r#"alice = "member""#,
        ]),
    ];
    for text in texts {
        let case = case_folder();
        case.space("team", &text);
        let spaces = loaded(&format!("spaces() of {text:?}"), case.spaces());

        let access = access_of(&spaces, "team");
        assert_eq!(access, &team_access(), "{text:?}");
        // The users first, then the groups, each in the byte order of the names.
        let in_order: Vec<_> = access.keys().cloned().collect();
        assert_eq!(
            in_order,
            [
                u("alice"),
                u("bob@corp.example"),
                g("CORP\\data leads"),
                g("eng")
            ],
            "{text:?}"
        );
    }
}

#[test]
fn case_21_a_space_without_the_key_or_with_an_empty_one_names_nobody() {
    let case = case_folder();
    case.folder("folderonly");
    case.space("nokey", "timezone = \"UTC\"\n");
    case.space("empty", "");
    case.space("table", "[access]\n");
    case.space("inline", "access = {}\n");
    case.space("users", "[access.users]\n");
    case.space("groups", "access = { groups = {} }\n");
    case.space("both", "[access.users]\n[access.groups]\n");

    let spaces = case.loaded_spaces();
    let mut eight = names(&spaces);
    eight.sort_unstable();
    assert_eq!(
        eight,
        [
            "both",
            "empty",
            "folderonly",
            "groups",
            "inline",
            "nokey",
            "table",
            "users"
        ]
    );
    for space in spaces.all() {
        assert!(
            space.access().is_empty(),
            "the access of {}",
            space.name().as_str()
        );
    }
    assert_eq!(space(&spaces, "folderonly").file(), None);

    // Without a main file there is no space file: the folder is the one space.
    let config = loaded(
        "no main file",
        pero_config::Config::load(None, &case.roots()),
    );
    assert!(config.administrators().is_empty());
    let spaces = loaded("the spaces without a main file", Spaces::load(&config));
    assert_eq!(names(&spaces), ["folderonly"]);
    assert!(access_of(&spaces, "folderonly").is_empty());
}

#[test]
fn case_22_the_same_text_as_a_user_and_as_a_group_names_two_subjects() {
    let case = case_folder();
    case.space(
        "team",
        "[access.users]\neng = \"member\"\n[access.groups]\neng = \"reader\"\n",
    );
    let spaces = case.loaded_spaces();
    assert_eq!(
        access_of(&spaces, "team"),
        &map(&[(u("eng"), MEMBER), (g("eng"), READER)])
    );
}

#[test]
fn case_23_a_name_is_taken_as_it_is_written() {
    let case = case_folder();
    // U+00E9 is one character and U+0301 the combining acute accent: both are in the file as
    // themselves.
    case.space(
        "team",
        lines(&[
            "[access.users]",
            r#"" alice" = "reader""#,
            r#""first.last" = "member""#,
            r#""x:y" = "reader""#,
            r#"1001 = "reader""#,
            "\"\u{e9}\" = \"member\"",
            "\"e\u{301}\" = \"reader\"",
            r#"Alice = "reader""#,
            r#"alice = "member""#,
            r#"root = "reader""#,
            r#"a-b_c = "reader""#,
            "[access.groups]",
            r#"'Domain Users' = "reader""#,
            r#""a\"b" = "member""#,
            r#"" " = "reader""#,
        ]),
    );

    let expected = map(&[
        (u(" alice"), READER),
        (u("first.last"), MEMBER),
        (u("x:y"), READER),
        (u("1001"), READER),
        (u("\u{e9}"), MEMBER),
        (u("e\u{301}"), READER),
        (u("Alice"), READER),
        (u("alice"), MEMBER),
        (u("root"), READER),
        (u("a-b_c"), READER),
        (g("Domain Users"), READER),
        (g("a\"b"), MEMBER),
        (g(" "), READER),
    ]);
    assert_eq!(expected.len(), 13);
    let spaces = case.loaded_spaces();
    assert_eq!(access_of(&spaces, "team"), &expected);
}

#[test]
fn case_24_access_is_the_own_value_of_a_space_and_is_never_inherited() {
    let team = "[access.groups]\neng = \"reader\"\n[access.users]\nalice = \"member\"\n";
    let alice_dev = "managed_by = \"api\"\nparent = \"team\"\nschedules_on = false\n\n\
                     [access.users]\nalice = \"member\"\n";
    let bare = "parent = \"team\"\n";

    // The part of the test cases: a child gets nothing from its parent.
    let case = case_folder();
    case.space("team", team);
    case.space("alice-dev", alice_dev);
    case.space("bare", bare);
    let spaces = case.loaded_spaces();

    assert_eq!(
        access_of(&spaces, "team"),
        &map(&[(u("alice"), MEMBER), (g("eng"), READER)])
    );
    // Without the group of the parent.
    assert_eq!(
        access_of(&spaces, "alice-dev"),
        &map(&[(u("alice"), MEMBER)])
    );
    assert!(access_of(&spaces, "bare").is_empty());

    let personal = space(&spaces, "alice-dev");
    assert_eq!(personal.parent(), Some(&space_name("team")));
    assert_eq!(personal.folder(), None);
    assert_eq!(personal.managed_by(), ManagedBy::Api);
    assert!(!personal.schedules_on());

    // The part that design review 1 added (its finding F1): a parent gets nothing from its
    // child. The same files, with one more entry at the end of the file of the child, which
    // the parent does not have.
    let case = case_folder();
    case.space("team", team);
    case.space("alice-dev", format!("{alice_dev}dana = \"reader\"\n"));
    case.space("bare", bare);
    let spaces = case.loaded_spaces();

    assert_eq!(
        access_of(&spaces, "team"),
        &map(&[(u("alice"), MEMBER), (g("eng"), READER)])
    );
    assert_eq!(
        access_of(&spaces, "alice-dev"),
        &map(&[(u("alice"), MEMBER), (u("dana"), READER)])
    );
    assert!(access_of(&spaces, "bare").is_empty());
}

#[test]
fn case_25_a_space_file_with_the_key_and_nothing_else_makes_its_space() {
    let case = case_folder();
    case.space("lone", "[access.users]\nalice = \"reader\"\n");
    let spaces = case.loaded_spaces();

    assert_eq!(names(&spaces), ["lone"]);
    let lone = space(&spaces, "lone");
    assert_eq!(lone.file(), Some(case.sf("lone").as_str()));
    assert_eq!(lone.managed_by(), ManagedBy::Folder);
    assert_eq!(lone.folder(), Some(case.text("spaces/lone").as_str()));
    assert_eq!(lone.access(), &map(&[(u("alice"), READER)]));
}

/// The thirteen values of a `Space` that case 26 compares: every one but the access.
fn other_values(space: &Space) -> impl PartialEq + Debug + '_ {
    (
        (
            space.name(),
            space.file(),
            space.managed_by(),
            space.parent(),
            space.folder(),
            space.apps_roots(),
        ),
        (
            space.timezone(),
            space.schedules_on(),
            space.vars(),
            space.pools(),
            space.notify_failed(),
            space.notify_recovered(),
            space.secrets_file(),
        ),
    )
}

#[test]
fn case_26_two_spaces_are_equal_only_when_their_access_is_equal() {
    let case = case_folder();
    let load = |text: &str| {
        case.space("prod", text);
        loaded(&format!("spaces() of {text:?}"), case.spaces())
    };

    let without = load(PROD);
    let with = load(&format!("{PROD}\n[access.groups]\neng = \"reader\"\n"));
    let other = load(&format!("{PROD}\n[access.groups]\neng = \"member\"\n"));
    let again = load(&format!(
        "{PROD}\n[access]\ngroups = {{ eng = \"reader\" }}\n"
    ));

    // No other value of a `Space` depends on the key.
    let (prod_without, prod_with) = (space(&without, "prod"), space(&with, "prod"));
    assert_eq!(other_values(prod_without), other_values(prod_with));
    assert!(prod_without.access().is_empty());
    assert_eq!(prod_with.access(), &map(&[(g("eng"), READER)]));
    assert_ne!(prod_without, prod_with);

    assert_ne!(without, with);
    assert_ne!(with, other);
    // The form of TOML does not show in the value.
    assert_eq!(with, again);
}

#[test]
fn case_27_a_value_of_the_wrong_type_is_refused_by_the_reader() {
    // The fourth row is the one that a reader without the guard against arrays would accept,
    // by the position of the two tables. For a value that is written with a table header,
    // and for a bare key with a dot, only the variant is fixed.
    let rows = [
        ("access = \"alice\"\n", At::Place(1, 10)),
        ("access = []\n", At::Place(1, 10)),
        ("access = 1\n", At::Place(1, 10)),
        (
            "access = [{ alice = \"member\" }, { eng = \"reader\" }]\n",
            At::Place(1, 10),
        ),
        ("[[access]]\nusers = { alice = \"member\" }\n", At::Anywhere),
        ("[access]\nusers = [\"alice\"]\n", At::Place(2, 9)),
        ("[access]\nusers = \"alice\"\n", At::Place(2, 9)),
        ("[access]\ngroups = true\n", At::Place(2, 10)),
        (
            "access = { users = [[\"alice\", \"member\"]] }\n",
            At::Place(1, 20),
        ),
        ("[[access.users]]\nalice = \"member\"\n", At::Anywhere),
        ("[access.users]\nalice = 1\n", At::Place(2, 9)),
        ("[access.users]\nalice = true\n", At::Place(2, 9)),
        ("[access.users]\nalice = [\"member\"]\n", At::Place(2, 9)),
        (
            "[access.users]\nalice = { level = \"member\" }\n",
            At::Place(2, 9),
        ),
        ("[access.users]\nfirst.last = \"member\"\n", At::Anywhere),
        ("[access.users.alice]\nlevel = \"member\"\n", At::Anywhere),
    ];
    for (text, at) in rows {
        let case = case_folder();
        case.space("team", text);
        assert_file(
            &format!("case 27, {text:?}"),
            case.spaces(),
            &case.sf("team"),
            at,
            None,
        );
    }
}

#[test]
fn case_28_an_unknown_key_of_the_table_is_refused_at_the_key() {
    // `tokens` is a key of a later wave: nothing of it is accepted and ignored.
    let rows = [
        ("[access]\ntokens = { a = \"reader\" }\n", (2, 1), "tokens"),
        ("[access.user]\nalice = \"member\"\n", (1, 9), "user"),
        ("[access.Users]\nalice = \"member\"\n", (1, 9), "Users"),
        ("[access]\nreader = [\"alice\"]\n", (2, 1), "reader"),
        ("access = { users = {}, group = {} }\n", (1, 24), "group"),
        ("[access]\nowner = \"alice\"\n", (2, 1), "owner"),
    ];
    for (text, (line, column), key) in rows {
        let case = case_folder();
        case.space("team", text);
        assert_file(
            &format!("case 28, {text:?}"),
            case.spaces(),
            &case.sf("team"),
            At::Place(line, column),
            Some(&unknown_field(key)),
        );
    }
}

#[test]
fn case_29_a_subject_twice_in_one_table_is_refused_at_the_line_of_the_second() {
    // TOML compares keys after it has read them: `alice` and `"alice"` are one key twice.
    let texts = [
        "[access.users]\nalice = \"member\"\nalice = \"reader\"\n",
        "[access.users]\nalice = \"member\"\n\"alice\" = \"member\"\n",
        "[access.groups]\n'eng' = \"member\"\n\"eng\" = \"reader\"\n",
        "[access.users]\nalice = \"member\"\n[access.users]\nbob = \"reader\"\n",
    ];
    for text in texts {
        let case = case_folder();
        case.space("team", text);
        assert_file(
            &format!("case 29, {text:?}"),
            case.spaces(),
            &case.sf("team"),
            At::Line(3),
            None,
        );
    }
}

#[test]
fn case_30_administrators_and_the_other_spellings_are_no_keys_of_a_space_file() {
    let rows = [
        (
            "[administrators]\nusers = [\"carol\"]\n",
            (1, 2),
            "administrators",
        ),
        (
            "administrators = { users = [\"carol\"] }\n",
            (1, 1),
            "administrators",
        ),
        ("owner = \"alice\"\n", (1, 1), "owner"),
        (
            "Access = { users = { alice = \"member\" } }\n",
            (1, 1),
            "Access",
        ),
        ("users = { alice = \"member\" }\n", (1, 1), "users"),
    ];
    for (text, (line, column), key) in rows {
        let case = case_folder();
        case.space("team", text);
        assert_file(
            &format!("case 30, {text:?}"),
            case.spaces(),
            &case.sf("team"),
            At::Place(line, column),
            Some(&unknown_field(key)),
        );
    }

    // The system space gets no access from a file: the file is refused for its name.
    let case = case_folder();
    case.space("system", "[access.users]\nalice = \"member\"\n");
    match case.spaces() {
        Err(ConfigError::ReservedSpace { file }) => assert_eq!(file, case.sf("system")),
        other => panic!("case 30: expected ConfigError::ReservedSpace, got {other:?}"),
    }
}

#[test]
fn case_31_the_level_administrator_is_refused_with_an_error_of_its_own() {
    let rows = [
        (
            "[access.users]\nalice = \"member\"\ncarol = \"administrator\"\n",
            (3, 9),
        ),
        ("[access.groups]\nops = 'administrator'\n", (2, 7)),
        (
            "access = { users = { carol = \"administrator\" } }\n",
            (1, 30),
        ),
    ];
    for (text, (line, column)) in rows {
        let case = case_folder();
        case.space("team", text);
        assert_value(
            &format!("case 31, {text:?}"),
            case.spaces(),
            "access",
            in_file(&case.sf("team"), line, column),
            admin_level(),
        );
    }
}

#[test]
fn case_32_every_other_text_is_no_level() {
    // The levels of a later wave, other letters, a space before or after, and the empty
    // text: texts are compared byte for byte.
    let values = [
        "admin",
        "runner",
        "draft_author",
        "draft",
        "Member",
        "READER",
        "",
        "reader ",
        " member",
        "owner",
        "none",
        "read",
        "administrators",
    ];
    for value in values {
        let case = case_folder();
        case.space("team", format!("[access.groups]\neng = \"{value}\"\n"));
        assert_value(
            &format!("case 32, the level {value:?}"),
            case.spaces(),
            "access",
            in_file(&case.sf("team"), 2, 7),
            no_level(value),
        );
    }

    // The file holds the escape of TOML for a line feed; the value holds the line feed, and
    // the chain stays on one line.
    let case = case_folder();
    case.space("team", lines(&["[access.users]", r#"alice = "mem\nber""#]));
    assert_value(
        "case 32, a level with a line feed",
        case.spaces(),
        "access",
        in_file(&case.sf("team"), 2, 9),
        no_level("mem\nber"),
    );
    let chain = chain(&refused("case 32, a level with a line feed", case.spaces()));
    assert!(
        !has_control(&chain),
        "case 32: the chain {chain:?} holds a control character"
    );
}

#[test]
fn case_33_an_empty_name_and_a_name_with_a_control_character_are_refused_at_the_key() {
    // In the third, fourth and fifth row the file holds an escape of TOML: a backslash and
    // what follows it. In the sixth row the file holds the tab itself.
    let rows = [
        (
            lines(&["[access.users]", r#""" = "member""#]),
            (2, 1),
            empty(),
        ),
        (
            lines(&["[access.groups]", r#"'' = "reader""#]),
            (2, 1),
            empty(),
        ),
        (
            lines(&["[access.groups]", r#""a\nb" = "reader""#]),
            (2, 1),
            control("a\nb"),
        ),
        (
            lines(&["[access.users]", r#"  "a\u0085" = "reader""#]),
            (2, 3),
            control("a\u{85}"),
        ),
        (
            lines(&["[access.users]", r#""\u007F" = "reader""#]),
            (2, 1),
            control("\u{7f}"),
        ),
        (
            lines(&["[access.users]", "\"a\tb\" = \"reader\""]),
            (2, 1),
            control("a\tb"),
        ),
        (
            lines(&[r#"access = { groups = { "" = "reader" } }"#]),
            (1, 23),
            empty(),
        ),
        (lines(&[r#"access.users."" = "member""#]), (1, 14), empty()),
    ];
    for (text, (line, column), source) in rows {
        let case = case_folder();
        case.space("team", &text);
        assert_value(
            &format!("case 33, {text:?}"),
            case.spaces(),
            "access",
            in_file(&case.sf("team"), line, column),
            source,
        );

        // The chain is one line, whatever the name holds.
        let chain = chain(&refused(&format!("case 33, {text:?}"), case.spaces()));
        assert!(
            !has_control(&chain),
            "case 33, {text:?}: the chain {chain:?} holds a control character"
        );
    }
}

#[test]
fn case_34_the_order_of_the_checks_in_a_space_file() {
    // The parts (a) to (g) use one case folder and replace the file of `team`.
    let case = case_folder();
    let sf = case.sf("team");

    // (a) The byte order of the names, and the name before the level.
    case.space(
        "team",
        "[access.users]\nzed = \"x\"\n\"\" = \"y\"\nbob = \"administrator\"\n",
    );
    assert_value(
        "case 34 (a)",
        case.spaces(),
        "access",
        in_file(&sf, 3, 1),
        empty(),
    );

    // (b) `Bob` stands before `bob` and before `zed`.
    case.space(
        "team",
        "[access.users]\nzed = \"x\"\nbob = \"administrator\"\nBob = \"y\"\n",
    );
    assert_value(
        "case 34 (b)",
        case.spaces(),
        "access",
        in_file(&sf, 4, 7),
        no_level("y"),
    );

    // (c) Users before groups, whatever the order of the file.
    case.space(
        "team",
        "[access.groups]\n\"\" = \"reader\"\n[access.users]\nalice = \"nope\"\n",
    );
    assert_value(
        "case 34 (c)",
        case.spaces(),
        "access",
        in_file(&sf, 4, 9),
        no_level("nope"),
    );

    // (d) `secrets_file` stands before `access`.
    case.space(
        "team",
        "secrets_file = \"rel\"\n[access.users]\nalice = \"nope\"\n",
    );
    assert_value(
        "case 34 (d)",
        case.spaces(),
        "secrets_file",
        in_file(&sf, 1, 16),
        ValueError::NotAbsolute {
            value: "rel".to_owned(),
        },
    );

    // (e) So does every other value of the file.
    case.space(
        "team",
        "[access.users]\nalice = \"nope\"\n[pools]\ndb = 0\n",
    );
    assert_value(
        "case 34 (e)",
        case.spaces(),
        "pools",
        in_file(&sf, 4, 6),
        ValueError::NotACount {
            value: "0".to_owned(),
        },
    );

    // (f) Before the parents.
    case.space(
        "team",
        "parent = \"nope\"\n[access.users]\nalice = \"nope\"\n",
    );
    assert_value(
        "case 34 (f)",
        case.spaces(),
        "access",
        in_file(&sf, 3, 9),
        no_level("nope"),
    );

    // (g) A column counts characters: U+00E9 is one character of two bytes.
    case.space("team", "  [access.users]\n    \"\u{e9}\"   =   \"adm\"\n");
    assert_value(
        "case 34 (g)",
        case.spaces(),
        "access",
        in_file(&sf, 2, 15),
        no_level("adm"),
    );

    // (h) The files in the byte order of their names.
    let case = case_folder();
    case.space("b", "managed_by = \"git\"\n");
    case.space("a", "[access.users]\nalice = \"nope\"\n");
    assert_value(
        "case 34 (h), the fault of a",
        case.spaces(),
        "access",
        in_file(&case.sf("a"), 2, 9),
        no_level("nope"),
    );
    case.space("a", "");
    assert_value(
        "case 34 (h), the fault of b",
        case.spaces(),
        "managed_by",
        in_file(&case.sf("b"), 1, 14),
        ValueError::NotAManagementMode {
            value: "git".to_owned(),
        },
    );

    // (i) Before the listing of the spaces root: a spaces root that is a regular file.
    let case = case_folder();
    write(&case.path("plain"), "x");
    case.space("team", "[access.users]\nalice = \"nope\"\n");
    let plain = case.text("plain");
    let config = loaded(
        "case 34 (i), config()",
        case.config(&[("PERO_DAEMON_SPACES_ROOT", plain.as_str())]),
    );
    assert_value(
        "case 34 (i), the fault of access",
        Spaces::load(&config),
        "access",
        in_file(&case.sf("team"), 2, 9),
        no_level("nope"),
    );
    case.space("team", "");
    match Spaces::load(&config) {
        Err(ConfigError::ReadSpacesRoot { path, .. }) => assert_eq!(path, plain, "case 34 (i)"),
        other => panic!("case 34 (i): expected ConfigError::ReadSpacesRoot, got {other:?}"),
    }
}

#[test]
fn case_35_the_chains_of_the_errors_of_a_space_file() {
    let case = case_folder();
    let sf = case.sf("prod");

    case.space(
        "prod",
        "[access.users]\nalice = \"member\"\ncarol = \"administrator\"\n",
    );
    assert_eq!(
        chain(&refused("case 35, the first", case.spaces())),
        format!(
            "the setting access is not valid in the configuration file {sf}, line 3, column 9: \
             a space does not give the level administrator: the administrators are named in the \
             main file, under the key administrators"
        )
    );

    case.space("prod", "[access.groups]\neng = \"admin\"\n");
    assert_eq!(
        chain(&refused("case 35, the second", case.spaces())),
        format!(
            "the setting access is not valid in the configuration file {sf}, line 2, column 7: \
             \"admin\" is not an access level of a space: expected reader or member"
        )
    );

    case.space("prod", "[access.users]\n\"\" = \"member\"\n");
    assert_eq!(
        chain(&refused("case 35, the third", case.spaces())),
        format!(
            "the setting access is not valid in the configuration file {sf}, line 2, column 1: \
             the value is empty"
        )
    );
}

#[test]
fn case_36_a_fault_of_access_fails_the_load_of_the_spaces_and_no_load_of_the_main_file() {
    let case = case_folder();
    case.space("team", "[access.users]\nalice = \"nope\"\n");

    let config = loaded("config()", case.config(&[]));
    loaded("client()", case.client(&[]));

    assert_value(
        "case 36",
        Spaces::load(&config),
        "access",
        in_file(&case.sf("team"), 2, 9),
        no_level("nope"),
    );
}
