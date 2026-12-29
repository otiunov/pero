//! Who may do what: the key `administrators` of the main file and the key `access` of a
//! space file, as the TOML reader gives them, and their checks.
//!
//! A name is the text of the file, byte for byte. Nothing here asks the system about a user
//! or a group: a name that nobody has is accepted and gives nobody anything.

use std::collections::{BTreeMap, BTreeSet};

use pero_contracts::api::AccessLevel;
use serde::Deserialize;
use toml::Spanned;

use crate::error::{ConfigError, ValueError};
use crate::tables::{Source, TableOnly};
use crate::value;

/// The key `administrators` of the main file.
const ADMINISTRATORS: &str = "administrators";
/// The key `access` of a space file.
const ACCESS: &str = "access";

/// Whom an access rule of the configuration names: a user or a group of the operating
/// system, by name. The name is the text of the configuration, byte for byte; nothing has
/// looked it up.
///
/// A subject that a load returns has a name that is not empty and holds no control
/// character. The variants are public and a value that is built by hand is not checked.
/// Every user is ordered before every group, and inside a kind the names are in their byte
/// order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccessSubject {
    /// The user of this name.
    User(String),
    /// Every user in the group of this name.
    Group(String),
}

impl AccessSubject {
    /// The name, of either kind.
    pub fn name(&self) -> &str {
        match self {
            AccessSubject::User(name) | AccessSubject::Group(name) => name,
        }
    }
}

/// The table `administrators` as the TOML reader gives it: two lists of names, each name
/// with its place. The names are not checked yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawAdministrators {
    users: Option<Vec<Spanned<String>>>,
    groups: Option<Vec<Spanned<String>>>,
}

/// One table of `access` as the TOML reader gives it: the names in their byte order, each
/// name and each level with its place.
type RawLevels = BTreeMap<Spanned<String>, Spanned<String>>;

/// What makes a subject of a name: one of the two variants of `AccessSubject`.
type Kind = fn(String) -> AccessSubject;

/// The table `access` as the TOML reader gives it. Nothing is checked yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawAccess {
    users: Option<TableOnly<RawLevels>>,
    groups: Option<TableOnly<RawLevels>>,
}

/// The administrators that the main file names: the elements of `users` in the order of the
/// array, then those of `groups`, whatever the order of the two keys in the file. For each
/// element the text of the name is checked first, and then that the list has not named it
/// before. The first fault is reported, at the element.
pub(crate) fn administrators(
    source: Source<'_>,
    raw: Option<&TableOnly<RawAdministrators>>,
) -> Result<BTreeSet<AccessSubject>, ConfigError> {
    let mut subjects = BTreeSet::new();
    let Some(TableOnly(raw)) = raw else {
        return Ok(subjects);
    };
    let kinds: [(&Option<Vec<Spanned<String>>>, Kind); 2] = [
        (&raw.users, AccessSubject::User),
        (&raw.groups, AccessSubject::Group),
    ];
    for (names, kind) in kinds {
        for name in names.iter().flatten() {
            source.checked(ADMINISTRATORS, name, |name| {
                value::check_text(name)?;
                // A user and a group of one name are two subjects, so the set tells a name
                // that one list holds twice from a name that both lists hold.
                if !subjects.insert(kind(name.clone())) {
                    return Err(ValueError::NamedTwice {
                        value: name.clone(),
                    });
                }
                Ok(())
            })?;
        }
    }
    Ok(subjects)
}

/// The access that a space file gives: the entries of `users` in the byte order of their
/// names, then those of `groups`, whatever the order in the file. For each entry the name is
/// checked first, at the key, and then the level, at the value. The first fault is reported.
pub(crate) fn access(
    source: Source<'_>,
    raw: Option<&TableOnly<RawAccess>>,
) -> Result<BTreeMap<AccessSubject, AccessLevel>, ConfigError> {
    let mut levels = BTreeMap::new();
    let Some(TableOnly(raw)) = raw else {
        return Ok(levels);
    };
    let kinds: [(&Option<TableOnly<RawLevels>>, Kind); 2] = [
        (&raw.users, AccessSubject::User),
        (&raw.groups, AccessSubject::Group),
    ];
    for (entries, kind) in kinds {
        let Some(TableOnly(entries)) = entries else {
            continue;
        };
        for (name, text) in entries {
            let subject = source.checked(ACCESS, name, |name| {
                value::check_text(name).map(|()| kind(name.clone()))
            })?;
            let given = source.checked(ACCESS, text, |text| level(text))?;
            levels.insert(subject, given);
        }
    }
    Ok(levels)
}

/// The level that a space gives for a text: exactly `reader` or `member`, compared byte for
/// byte. The text `administrator` has an error of its own, which says where the
/// administrators are named.
fn level(text: &str) -> Result<AccessLevel, ValueError> {
    if text == AccessLevel::Reader.as_str() {
        Ok(AccessLevel::Reader)
    } else if text == AccessLevel::Member.as_str() {
        Ok(AccessLevel::Member)
    } else if text == AccessLevel::Administrator.as_str() {
        Err(ValueError::AdministratorLevel)
    } else {
        Err(ValueError::NotAnAccessLevel {
            value: text.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ValueOrigin;
    use crate::file;

    const FILE: &str = "/e/spaces.d/team.toml";

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Document {
        administrators: Option<TableOnly<RawAdministrators>>,
        access: Option<TableOnly<RawAccess>>,
    }

    fn read_administrators(text: &str) -> Result<BTreeSet<AccessSubject>, ConfigError> {
        let document: Document = file::parse(FILE, text)?;
        administrators(
            Source { file: FILE, text },
            document.administrators.as_ref(),
        )
    }

    fn read_access(text: &str) -> Result<BTreeMap<AccessSubject, AccessLevel>, ConfigError> {
        let document: Document = file::parse(FILE, text)?;
        access(Source { file: FILE, text }, document.access.as_ref())
    }

    /// The setting, the line, the column and the source of a refused value.
    fn refused<T: std::fmt::Debug>(
        result: Result<T, ConfigError>,
    ) -> (&'static str, usize, usize, ValueError) {
        match result {
            Err(ConfigError::Value {
                setting,
                origin: ValueOrigin::File { file, line, column },
                source,
            }) => {
                assert_eq!(file, FILE);
                (setting, line, column, source)
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    fn no_level(value: &str) -> ValueError {
        ValueError::NotAnAccessLevel {
            value: value.to_owned(),
        }
    }

    fn user(name: &str) -> AccessSubject {
        AccessSubject::User(name.to_owned())
    }

    fn group(name: &str) -> AccessSubject {
        AccessSubject::Group(name.to_owned())
    }

    // Test case 43. The match has no wildcard arm: a level that the contracts add later does
    // not compile here until somebody has said whether a space gives it.
    #[test]
    fn a_space_gives_the_reader_and_the_member_level_and_never_the_administrator_level() {
        for given in [
            AccessLevel::Reader,
            AccessLevel::Member,
            AccessLevel::Administrator,
        ] {
            let expected = match given {
                AccessLevel::Reader => Ok(AccessLevel::Reader),
                AccessLevel::Member => Ok(AccessLevel::Member),
                AccessLevel::Administrator => Err(ValueError::AdministratorLevel),
            };
            assert_eq!(level(given.as_str()), expected, "{given}");

            // The same through a space file, as the level of an entry.
            let text = format!("[access.users]\nalice = \"{}\"\n", given.as_str());
            match expected {
                Ok(given) => assert_eq!(
                    read_access(&text).unwrap(),
                    BTreeMap::from([(user("alice"), given)])
                ),
                Err(source) => assert_eq!(refused(read_access(&text)), ("access", 2, 9, source)),
            }
        }
    }

    // S5, "Texts are compared byte for byte": only the exact text `administrator` has the
    // error that points to the main file. The word in another case, or with a space around
    // it, is a text that is no level, as `Member` and `reader ` are.
    #[test]
    fn the_word_administrator_in_another_case_or_with_a_space_is_no_level() {
        assert_eq!(level("administrator"), Err(ValueError::AdministratorLevel));
        for text in [
            "Administrator",
            "ADMINISTRATOR",
            "administratoR",
            " administrator",
            "administrator ",
            " administrator ",
            "administrator\t",
            "\u{a0}administrator",
            "administrators",
            "administrato",
        ] {
            assert_eq!(level(text), Err(no_level(text)), "{text:?}");
        }
        for text in ["Reader", "MEMBER", " reader", "member ", ""] {
            assert_eq!(level(text), Err(no_level(text)), "{text:?}");
        }

        // The same through a space file.
        for text in ["Administrator", " administrator", "administrator "] {
            let file = format!("[access.groups]\nops = \"{text}\"\n");
            assert_eq!(
                refused(read_access(&file)),
                ("access", 2, 7, no_level(text)),
                "{text:?}"
            );
        }
    }

    // S6, "For each entry the name comes first and then the level. The first fault is
    // reported": the level of an entry is checked before the name of the entry that follows
    // it in the byte order, so the names of a table are not all checked first.
    #[test]
    fn the_level_of_an_entry_is_checked_before_the_name_of_the_next_entry() {
        let text = "[access.users]\na = \"nope\"\n\"b\\tc\" = \"reader\"\n";
        assert_eq!(
            refused(read_access(text)),
            ("access", 2, 5, no_level("nope"))
        );
        // In the other order of the file too: the byte order of the names decides.
        let text = "[access.users]\n\"b\\tc\" = \"reader\"\na = \"nope\"\n";
        assert_eq!(
            refused(read_access(text)),
            ("access", 3, 5, no_level("nope"))
        );
        // With a valid level in front, the name of the second entry is the first fault.
        let text = "[access.users]\na = \"member\"\n\"b\\tc\" = \"nope\"\n";
        assert_eq!(
            refused(read_access(text)),
            (
                "access",
                3,
                1,
                ValueError::ControlCharacter {
                    value: "b\tc".to_owned()
                }
            )
        );
        // The level of the last user comes before the name of the first group.
        let text = "[access.groups]\n\"\" = \"reader\"\n[access.users]\nz = \"administrator\"\n";
        assert_eq!(
            refused(read_access(text)),
            ("access", 4, 5, ValueError::AdministratorLevel)
        );
    }

    #[test]
    fn the_administrators_are_checked_users_first_and_each_name_before_its_repetition() {
        assert_eq!(
            read_administrators(
                "[administrators]\ngroups = [\"ops\", \"a b\"]\nusers = [\"ops\"]\n"
            )
            .unwrap(),
            BTreeSet::from([user("ops"), group("ops"), group("a b")])
        );
        assert_eq!(read_administrators("").unwrap(), BTreeSet::new());
        assert_eq!(
            read_administrators("administrators = { users = [] }\n").unwrap(),
            BTreeSet::new()
        );

        let twice = |value: &str| ValueError::NamedTwice {
            value: value.to_owned(),
        };
        assert_eq!(
            refused(read_administrators(
                "[administrators]\ngroups = [\"\"]\nusers = [\"a\", \"b\", 'a']\n"
            )),
            ("administrators", 3, 20, twice("a"))
        );
        assert_eq!(
            refused(read_administrators(
                "[administrators]\nusers = [\"\", \"\"]\n"
            )),
            ("administrators", 2, 10, ValueError::Empty)
        );
        // A repetition is reported before a refused text that follows it.
        assert_eq!(
            refused(read_administrators(
                "[administrators]\ngroups = [\"g\", \"g\", \"a\\u0000\"]\n"
            )),
            ("administrators", 2, 16, twice("g"))
        );
    }

    #[test]
    fn an_array_in_the_place_of_a_table_and_an_unknown_key_are_refused_by_the_reader() {
        for text in [
            "administrators = [[\"carol\"], [\"ops\"]]\n",
            "[administrators]\ntokens = []\n",
            "[administrators]\nusers = [[\"carol\"]]\n",
        ] {
            assert!(
                matches!(read_administrators(text), Err(ConfigError::File { .. })),
                "{text}"
            );
        }
        for text in [
            "access = [{ alice = \"member\" }, { eng = \"reader\" }]\n",
            "access = { users = [[\"alice\", \"member\"]] }\n",
            "access = { users = [] }\n",
            "[access]\ntokens = {}\n",
            "[access.users]\nalice = 1\n",
            "[access.users]\nfirst.last = \"member\"\n",
        ] {
            assert!(
                matches!(read_access(text), Err(ConfigError::File { .. })),
                "{text}"
            );
        }
    }

    #[test]
    fn a_subject_has_its_name_and_users_come_before_groups() {
        assert_eq!(user("alice").name(), "alice");
        assert_eq!(group("Domain Users").name(), "Domain Users");
        assert!(user("z") < group("a"));
        assert!(user("B") < user("a"));
        assert_ne!(user("eng"), group("eng"));
    }
}
