//! Cases 1 to 8: what the crate exports for the secrets, the traits of its types, the type
//! of a value, and the exact texts of the errors (specification, sections 5.3 and 5.4, D15,
//! D17, V1, V2, G2).

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Debug;
use std::io::ErrorKind;

use pero_config::{
    EnvFileSecrets, MAX_SECRET_BYTES, SecretLineError, SecretProvider, SecretValue, SecretsError,
    Space, Spaces, ValueError,
};
use pero_contracts::SpaceName;
use pero_contracts::workflow::SecretName;

use crate::support::{case_folder, chain, has_control, ready, secret, secret_list, space_name};

/// The secrets file of the cases 6 and 7. Nothing exists there, and nothing looks.
const FILE: &str = "/etc/pero/secrets/prod.env";

#[test]
fn case_01_the_crate_root_exports_the_items_and_the_bound_of_a_value_is_32768() {
    let max_secret_bytes: usize = MAX_SECRET_BYTES;
    assert_eq!(max_secret_bytes, 32_768);

    fn exported<T>() {}
    fn exported_provider<P: SecretProvider>() {}
    exported::<EnvFileSecrets>();
    exported::<SecretValue>();
    exported::<SecretsError>();
    exported::<SecretLineError>();
    exported_provider::<EnvFileSecrets>();
}

fn is_a_value<T: Debug + Clone + PartialEq + Eq + Send + Sync + 'static>() {}
fn is_an_error<E: Error + Send + Sync + 'static>() {}
fn is_debug_and_shared<T: Debug + Send + Sync + 'static>() {}

#[test]
fn case_02_the_types_have_the_traits_and_the_functions_the_signatures_of_the_specification() {
    is_a_value::<EnvFileSecrets>();
    is_a_value::<SecretLineError>();

    is_an_error::<SecretsError>();
    is_an_error::<SecretLineError>();
    is_debug_and_shared::<SecretsError>();

    is_debug_and_shared::<SecretValue>();

    let _new: fn(&Spaces) -> EnvFileSecrets = EnvFileSecrets::new;
    let _from_string: fn(String) -> SecretValue = SecretValue::new;
    let _from_str: fn(&'static str) -> SecretValue = SecretValue::new;
    let _expose: fn(&SecretValue) -> &str = SecretValue::expose;
    let _secrets_file: fn(&Space) -> Option<&str> = Space::secrets_file;
}

/// `Fixed` of case 3: a provider of the test, which holds a map from names to texts.
struct Fixed {
    secrets: BTreeMap<SecretName, String>,
}

impl SecretProvider for Fixed {
    async fn names(&self, _space: &SpaceName) -> Result<BTreeSet<SecretName>, SecretsError> {
        Ok(self.secrets.keys().cloned().collect())
    }

    async fn fetch(
        &self,
        space: &SpaceName,
        names: &[SecretName],
    ) -> Result<BTreeMap<SecretName, SecretValue>, SecretsError> {
        let missing: BTreeSet<SecretName> = names
            .iter()
            .filter(|name| !self.secrets.contains_key(*name))
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(SecretsError::NotDefined {
                space: space.clone(),
                names: missing.into_iter().collect(),
            });
        }
        Ok(names
            .iter()
            .filter_map(|name| {
                self.secrets
                    .get(name)
                    .map(|text| (name.clone(), SecretValue::new(text.as_str())))
            })
            .collect())
    }
}

/// `count` of case 3: generic over the trait, without a `Send` bound.
async fn count<P: SecretProvider>(provider: &P, space: &SpaceName) -> usize {
    let names = match provider.names(space).await {
        Ok(names) => names,
        Err(error) => panic!("names failed: {error:?}"),
    };
    let names: Vec<SecretName> = names.into_iter().collect();
    match provider.fetch(space, &names).await {
        Ok(values) => values.len(),
        Err(error) => panic!("fetch failed: {error:?}"),
    }
}

#[test]
fn case_03_the_trait_is_implemented_outside_the_crate_and_used_through_generics() {
    let fixed = Fixed {
        secrets: BTreeMap::from([
            (secret("A"), "made-up-1".to_owned()),
            (secret("B"), "made-up-2".to_owned()),
        ]),
    };
    assert_eq!(ready(count(&fixed, &space_name("prod"))), 2);

    // The provider of the test refuses a name that it does not hold.
    match ready(fixed.fetch(&space_name("prod"), &secret_list(&["A", "NOWHERE"]))) {
        Err(SecretsError::NotDefined { space, names }) => {
            assert_eq!(space, space_name("prod"));
            assert_eq!(names, secret_list(&["NOWHERE"]));
        }
        other => panic!("expected SecretsError::NotDefined, got {other:?}"),
    }

    let case = case_folder();
    case.keyed("prod", "");
    case.secrets("prod", "A=made-up-1\n");
    assert_eq!(ready(count(&case.provider(), &space_name("prod"))), 1);
}

#[test]
fn case_04_a_value_keeps_its_text_and_its_debug_form_never_shows_it() {
    for text in ["", " a b ", "a\nb", "a\0b", "dünï"] {
        let from_str = SecretValue::new(text);
        assert_eq!(from_str.expose(), text, "from a &str: {text:?}");
        let from_string = SecretValue::new(text.to_owned());
        assert_eq!(from_string.expose(), text, "from a String: {text:?}");
    }

    let value = SecretValue::new("made-up-value-1");
    assert_eq!(format!("{value:?}"), "SecretValue(..)");
    assert_eq!(format!("{value:#?}"), "SecretValue(..)");
    let empty = SecretValue::new("");
    assert_eq!(format!("{empty:?}"), "SecretValue(..)");
    assert_eq!(format!("{empty:#?}"), "SecretValue(..)");
    let some = Some(value);
    assert_eq!(format!("{some:?}"), "Some(SecretValue(..))");
}

/// The check of case 5, as `test-cases.md` gives it. A type passes when the last line
/// compiles. With an implementation of one of the traits, two implementations of `Ambiguous`
/// fit and the compiler cannot choose (error E0283).
macro_rules! implements_none_of {
    ($type:ty: $($trait:path),+ $(,)?) => {{
        trait Ambiguous<A> {
            fn check() {}
        }
        impl<T: ?Sized> Ambiguous<()> for T {}
        $({
            #[allow(dead_code)]
            struct Implemented;
            impl<T: ?Sized + $trait> Ambiguous<Implemented> for T {}
        })+
        let _ = <$type as Ambiguous<_>>::check;
    }};
}

#[test]
fn case_05_a_value_cannot_be_printed_copied_compared_written_or_turned_into_a_text() {
    // The check is the compilation of this test target.
    implements_none_of!(
        SecretValue: std::fmt::Display,
        Clone,
        PartialEq,
        Default,
        serde::Serialize,
        AsRef<str>,
        AsRef<[u8]>,
        std::borrow::Borrow<str>,
        std::ops::Deref,
        Into<String>,
    );
}

/// G2 for one message: it starts in lower case, has no full stop at its end and is one line
/// without a control character.
fn assert_is_a_message(text: &str) {
    assert!(
        text.chars().next().is_some_and(char::is_lowercase),
        "{text:?} does not start in lower case"
    );
    assert!(!text.ends_with('.'), "{text:?} ends with a full stop");
    assert!(!has_control(text), "{text:?} holds a control character");
}

#[test]
fn case_06_every_error_of_the_provider_prints_the_text_of_the_specification() {
    let prod = space_name("prod");
    let archive = space_name("archive");
    let file = FILE.to_owned();

    let without_source: [(SecretsError, &str); 8] = [
        (
            SecretsError::UnknownSpace {
                space: space_name("nope"),
            },
            "there is no space nope",
        ),
        (
            SecretsError::NotAFile {
                space: prod.clone(),
                file: file.clone(),
            },
            "the secrets file /etc/pero/secrets/prod.env of the space prod is not a regular file",
        ),
        (
            SecretsError::OpenToOthers {
                space: prod.clone(),
                file: file.clone(),
                mode: 0o644,
            },
            "the secrets file /etc/pero/secrets/prod.env of the space prod has the mode 0644, \
             which lets other users reach it: only its owner may have a permission, as with the \
             mode 0600",
        ),
        (
            SecretsError::OpenToOthers {
                space: prod.clone(),
                file: file.clone(),
                mode: 0o4060,
            },
            "the secrets file /etc/pero/secrets/prod.env of the space prod has the mode 4060, \
             which lets other users reach it: only its owner may have a permission, as with the \
             mode 0600",
        ),
        (
            SecretsError::FileTooLarge {
                space: prod.clone(),
                file: file.clone(),
            },
            "the secrets file /etc/pero/secrets/prod.env of the space prod has more than \
             1048576 bytes",
        ),
        (
            SecretsError::NotUtf8 {
                space: prod.clone(),
                file: file.clone(),
                line: 3,
            },
            "the secrets file /etc/pero/secrets/prod.env of the space prod is not valid UTF-8 \
             at line 3",
        ),
        (
            SecretsError::NotDefined {
                space: archive.clone(),
                names: secret_list(&["PORTAL_TOKEN"]),
            },
            "the secret PORTAL_TOKEN is not defined in the space archive",
        ),
        (
            SecretsError::NotDefined {
                space: archive.clone(),
                names: secret_list(&["PORTAL_TOKEN", "S3_KEY"]),
            },
            "the secrets PORTAL_TOKEN, S3_KEY are not defined in the space archive",
        ),
    ];
    for (error, expected) in &without_source {
        let text = error.to_string();
        assert_eq!(text, *expected);
        assert_is_a_message(&text);
        assert!(error.source().is_none(), "{error:?} has a source");
    }

    // The two variants with a source.
    let read = SecretsError::Read {
        space: prod.clone(),
        file: file.clone(),
        source: std::io::Error::from(ErrorKind::NotFound),
    };
    let text = read.to_string();
    assert_eq!(
        text,
        "cannot read the secrets file /etc/pero/secrets/prod.env of the space prod"
    );
    assert_is_a_message(&text);
    assert!(read.source().is_some(), "Read has no source");

    let line = SecretsError::Line {
        space: prod.clone(),
        file: file.clone(),
        line: 4,
        source: SecretLineError::NoEquals,
    };
    let text = line.to_string();
    assert_eq!(
        text,
        "the secrets file /etc/pero/secrets/prod.env of the space prod is not valid at line 4"
    );
    assert_is_a_message(&text);
    assert!(line.source().is_some(), "Line has no source");

    // A control character of the path is replaced in the message only.
    let read = SecretsError::Read {
        space: prod.clone(),
        file: "/e/a\nb.env".to_owned(),
        source: std::io::Error::from(ErrorKind::PermissionDenied),
    };
    let text = read.to_string();
    assert_eq!(
        text,
        "cannot read the secrets file /e/a\u{fffd}b.env of the space prod"
    );
    assert_is_a_message(&text);
    match read {
        SecretsError::Read { file, .. } => assert_eq!(file, "/e/a\nb.env"),
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn case_07_every_fault_of_a_line_prints_the_text_of_the_specification() {
    let name = || secret("SLACK_TOKEN");
    let faults: [(SecretLineError, &str); 10] = [
        (
            SecretLineError::NoEquals,
            "the line is not a comment and has no '='",
        ),
        (
            SecretLineError::NotAName,
            "the text in front of '=' is not a secret name: such a name is made of A to Z, 0 to \
             9 and '_', starts with a letter, has at most 64 characters and stands directly in \
             front of '='",
        ),
        (
            SecretLineError::Duplicate {
                name: name(),
                first_line: 2,
            },
            "the secret SLACK_TOKEN is already defined at line 2",
        ),
        (
            SecretLineError::Space { name: name() },
            "the value of the secret SLACK_TOKEN holds a space or a tab and is not in quotes",
        ),
        (
            SecretLineError::Unclosed { name: name() },
            "the value of the secret SLACK_TOKEN starts with a quote that nothing closes",
        ),
        (
            SecretLineError::AfterQuote { name: name() },
            "the value of the secret SLACK_TOKEN goes on after the quote that closes it",
        ),
        (
            // Between `part of` and `or` stand two backslashes, and after `or` a backslash
            // and a double quote.
            SecretLineError::Escape { name: name() },
            r#"the value of the secret SLACK_TOKEN is in double quotes and holds a backslash that is not part of \\ or \": these two are the only escapes, and a value in single quotes takes a backslash as it is"#,
        ),
        (
            SecretLineError::ControlCharacter { name: name() },
            "the value of the secret SLACK_TOKEN holds a control character",
        ),
        (
            SecretLineError::Empty { name: name() },
            "the value of the secret SLACK_TOKEN is empty",
        ),
        (
            SecretLineError::TooLong { name: name() },
            "the value of the secret SLACK_TOKEN has more than 32768 bytes",
        ),
    ];
    for (fault, expected) in &faults {
        let text = fault.to_string();
        assert_eq!(text, *expected);
        assert_is_a_message(&text);
        assert!(fault.source().is_none(), "{fault:?} has a source");
    }

    let line = SecretsError::Line {
        space: space_name("prod"),
        file: FILE.to_owned(),
        line: 4,
        source: SecretLineError::Empty { name: name() },
    };
    let text = chain(&line);
    assert_eq!(
        text,
        "the secrets file /etc/pero/secrets/prod.env of the space prod is not valid at line 4: \
         the value of the secret SLACK_TOKEN is empty"
    );
    assert_is_a_message(&text);
}

#[test]
fn case_08_the_three_new_faults_of_a_value_print_the_text_of_the_specification() {
    let socket = ValueError::SecretsFileOverlapsSocket {
        value: "/run/pero".to_owned(),
        socket: "/run/pero/pero.sock".to_owned(),
    };
    assert_eq!(
        socket.to_string(),
        "\"/run/pero\" and the socket /run/pero/pero.sock overlap: a secrets file may not be \
         the socket, and neither may lie inside the other"
    );

    let spaces_root = ValueError::SecretsFileInSpacesRoot {
        value: "/srv/spaces/prod/.env".to_owned(),
        spaces_root: "/srv/spaces".to_owned(),
    };
    assert_eq!(
        spaces_root.to_string(),
        "\"/srv/spaces/prod/.env\" and the spaces root /srv/spaces overlap: a secrets file lies \
         outside the spaces root, which is usually a repository"
    );

    let folder = ValueError::SecretsFileInFolder {
        value: "/srv/repos/prod/.env".to_owned(),
        folder: "/srv/repos/prod".to_owned(),
    };
    assert_eq!(
        folder.to_string(),
        "\"/srv/repos/prod/.env\" and the folder /srv/repos/prod of the space overlap: a secrets \
         file lies outside the folder of its space, which is usually a repository"
    );
}
