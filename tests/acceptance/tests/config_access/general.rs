//! Cases 40 and 41: no text of the two keys makes a load panic (G1), and every row of the
//! table of settings is read (T1).

use pero_config::{ClientConfig, Config, ConfigError, Environment, SETTINGS, ValueOrigin};

use crate::support::{MEMBER, READER, access_of, case_folder, g, map, set, u};

#[test]
fn case_40_large_tables_long_names_and_broken_documents_do_not_panic() {
    let case = case_folder();

    // 5 000 users in one table.
    let mut text = String::from("[access.users]\n");
    let mut expected = Vec::new();
    for n in 0..5000 {
        text.push_str(&format!("user{n:04} = \"reader\"\n"));
        expected.push((u(&format!("user{n:04}")), READER));
    }
    case.space("team", &text);
    let spaces = case.loaded_spaces();
    assert_eq!(access_of(&spaces, "team").len(), 5000);
    assert_eq!(access_of(&spaces, "team"), &map(&expected));

    // A name of 100 000 letters, as a bare key and as an element.
    let long = "n".repeat(100_000);
    case.space("team", format!("[access.groups]\n{long} = \"member\"\n"));
    let spaces = case.loaded_spaces();
    assert_eq!(access_of(&spaces, "team"), &map(&[(g(&long), MEMBER)]));

    case.main(format!("[administrators]\nusers = [\"{long}\"]\n"));
    assert_eq!(case.loaded_config().administrators(), &set(&[u(&long)]));

    // Documents that are not read. The second has two faults, a level that is no string and
    // an empty name: the fault of the document is the one that is reported. Only the variant
    // is checked.
    let texts = [
        "access.users.a.b.c.d = 1\n",
        "[access.users]\n\"\" = 1\n",
        "access = { users = { a = \"reader\" }\n",
        "[access.users\n",
        "[access.users]\na = \"reader\nb = \"member\"\n",
        "[access.users]\n\u{feff}a = \"reader\"\n",
    ];
    for text in texts {
        case.space("team", text);
        match case.spaces() {
            Err(ConfigError::File { .. }) => {}
            other => panic!("case 40, {text:?}: expected ConfigError::File, got {other:?}"),
        }
    }
}

#[test]
fn case_41_every_row_of_the_table_of_settings_is_read() {
    // The one character U+0001 is a value that no setting accepts. The rows are walked and
    // not counted.
    for row in SETTINGS {
        let env = Environment::new([(row.variable, "\u{1}")]);
        let loads = [
            ("Config::load", Config::load(None, &env).map(drop)),
            (
                "ClientConfig::load",
                ClientConfig::load(None, &env).map(drop),
            ),
        ];
        for (load, result) in loads {
            match result {
                Err(ConfigError::Value {
                    setting, origin, ..
                }) => {
                    assert_eq!(setting, row.name, "{load} with {}", row.variable);
                    assert_eq!(
                        origin,
                        ValueOrigin::Variable {
                            variable: row.variable
                        },
                        "{load} with {}",
                        row.variable
                    );
                }
                other => panic!(
                    "{load} with {} set to U+0001: expected ConfigError::Value, got {other:?}",
                    row.variable
                ),
            }
        }
    }
}
