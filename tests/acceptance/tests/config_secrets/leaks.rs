//! Cases 62 to 64: no value leaves the crate, every chain of an error is one message, and
//! no bytes of a secrets file make a call panic (specification, V3, V4, D14, E13, G1, G2).

use std::error::Error;
use std::fmt::Debug;
use std::sync::{Mutex, Once};

use pero_config::{SecretLineError, SecretValue, SecretsError};

use crate::support::{
    CaseFolder, case_folder, chain, create_folder, fetch_of, has_control, names_of, rename, secret,
};

/// `C` of the test cases. It stands for a value; it is made up.
const CANARY: &str = "canary-made-up-7f3a9c";

/// What no collected text may hold: the whole canary and its tail, as case 62 says, and its
/// two other parts, `canary` and `made-up` (design review 1, finding 2). No name of a space
/// or of a secret and no path of the case holds one of them.
const NEEDLES: [&str; 4] = [CANARY, "7f3a9c", "canary", "made-up"];

/// The logger of case 62: it keeps the target and the text of every record.
struct Listener {
    records: Mutex<Vec<(String, String)>>,
}

impl Listener {
    fn records(&self) -> Vec<(String, String)> {
        match self.records.lock() {
            Ok(records) => records.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }
}

impl log::Log for Listener {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let entry = (record.target().to_owned(), record.args().to_string());
        match self.records.lock() {
            Ok(mut records) => records.push(entry),
            Err(poisoned) => poisoned.into_inner().push(entry),
        }
    }

    fn flush(&self) {}
}

static LISTENER: Listener = Listener {
    records: Mutex::new(Vec::new()),
};
static INSTALL: Once = Once::new();

/// Installs the one logger of the test process, once, with the level `Trace`.
fn listen() -> &'static Listener {
    INSTALL.call_once(|| {
        if let Err(error) = log::set_logger(&LISTENER) {
            panic!("the test process has a logger already, and case 62 needs its own: {error}");
        }
        log::set_max_level(log::LevelFilter::Trace);
    });
    &LISTENER
}

/// The texts that case 62 collects, each with what it is.
#[derive(Default)]
struct Collected {
    texts: Vec<(String, String)>,
    errors: Vec<SecretsError>,
}

impl Collected {
    fn add(&mut self, what: &str, text: String) {
        self.texts.push((what.to_owned(), text));
    }

    /// `{:?}` and `{:#?}` of a value.
    fn debug(&mut self, what: &str, value: &impl Debug) {
        self.add(&format!("{what}, {{:?}}"), format!("{value:?}"));
        self.add(&format!("{what}, {{:#?}}"), format!("{value:#?}"));
    }

    /// Of an error: `Display`, `{:?}`, `{:#?}`, the chain, and `Display` and `{:?}` of every
    /// source in its chain. Of an `Ok`: `{:?}` and `{:#?}`.
    fn result<T: Debug>(&mut self, what: &str, result: Result<T, SecretsError>) {
        match result {
            Ok(value) => self.debug(&format!("{what}, the answer"), &value),
            Err(error) => {
                self.add(&format!("{what}, Display"), error.to_string());
                self.debug(&format!("{what}, the error"), &error);
                self.add(&format!("{what}, the chain"), chain(&error));
                let mut source = error.source();
                while let Some(cause) = source {
                    self.add(&format!("{what}, Display of a source"), cause.to_string());
                    self.add(&format!("{what}, {{:?}} of a source"), format!("{cause:?}"));
                    source = cause.source();
                }
                self.errors.push(error);
            }
        }
    }
}

/// Whether a fault of a line is of one kind.
type IsFault = fn(&SecretLineError) -> bool;

/// The list “Canary” of the test cases. The last text is a valid file.
fn canary_texts() -> Vec<Vec<u8>> {
    let c = CANARY;
    let v = "v".repeat(32_768);
    let h = "#".repeat(1_048_577);
    let mut texts: Vec<Vec<u8>> = [
        format!("{c}\n"),
        format!("{c}=x\n"),
        format!("{c}==\n"),
        format!("export {c}\n"),
        format!("a{c}={c}\n"),
        format!("A {c}\n"),
        format!("A={c} {c}\n"),
        format!("A={c} # {c}\n"),
        format!("A='{c}\n"),
        format!("A=\"{c}\n"),
        format!("A='{c}' {c}\n"),
        // A backslash and the letter n between the two.
        format!("A=\"{c}\\n{c}\"\n"),
        format!("A={c}\u{7}\n"),
        format!("A='{c}\t'\n"),
        format!("A={c}\nA={c}\n"),
        format!("A={c}\nB=\n"),
        format!("B=\nA={c}\n"),
        format!("A={v}{c}\n"),
    ]
    .into_iter()
    .map(String::into_bytes)
    .collect();
    texts.push([b"A=".as_slice(), c.as_bytes(), b"\xFF\n"].concat());
    texts.push([b"\xFFA=".as_slice(), c.as_bytes(), b"\n"].concat());
    texts.push(format!("A={c}\n{h}").into_bytes());
    texts.push(format!("-----BEGIN {c}-----\n{c}==\n-----END-----\n").into_bytes());
    texts.push(format!("A={c}\n").into_bytes());
    texts
}

/// A case folder whose path holds none of the needles. The name of a temporary folder is
/// made of random letters and digits, so one that holds `canary` is possible, if unlikely.
fn case_folder_without_a_needle() -> CaseFolder {
    for _ in 0..8 {
        let case = case_folder();
        if !NEEDLES.iter().any(|needle| case.t().contains(needle)) {
            return case;
        }
    }
    panic!(
        "case 62: the path of the system's temporary folder holds one of the texts {NEEDLES:?}, \
         which the case looks for in the messages: point TMPDIR to another folder"
    );
}

#[test]
fn case_62_no_error_no_debug_text_and_no_log_record_holds_a_value_or_a_text_of_a_line() {
    let listener = listen();
    // The listener hears: a record of the test itself arrives.
    log::info!(target: "config_secrets_case_62", "the listener of the case hears");
    assert!(
        listener
            .records()
            .iter()
            .any(|(target, _)| target == "config_secrets_case_62"),
        "the logger of the test did not get the record of the test itself"
    );

    let case = case_folder_without_a_needle();
    case.keyed("prod", "");
    case.keyed("dev", "parent = \"prod\"\n");
    case.secrets("dev", format!("OWN={CANARY}\n"));

    let mut collected = Collected::default();
    for (row, bytes) in canary_texts().iter().enumerate() {
        let what = format!("canary text {}", row + 1);
        case.secrets("prod", bytes);
        let provider = case.provider();
        collected.debug(&format!("{what}, the provider"), &provider);
        collected.result(&format!("{what}, names(prod)"), names_of(&provider, "prod"));
        collected.result(&format!("{what}, names(dev)"), names_of(&provider, "dev"));
        collected.result(
            &format!("{what}, fetch(prod, [A])"),
            fetch_of(&provider, "prod", &["A"]),
        );
        collected.result(
            &format!("{what}, fetch(dev, [A, OWN])"),
            fetch_of(&provider, "dev", &["A", "OWN"]),
        );
        collected.result(
            &format!("{what}, fetch(prod, [NOWHERE])"),
            fetch_of(&provider, "prod", &["NOWHERE"]),
        );
    }

    // After the list the file is the last text, which is valid.
    case.mode("prod", 0o644);
    collected.result("the mode 0644, names(prod)", case.names("prod"));
    case.mode("prod", 0o600);

    collected.debug("the spaces", &case.loaded_spaces());

    let answer = match case.fetch("prod", &["A"]) {
        Ok(answer) => answer,
        Err(error) => panic!("case 62: the last fetch must succeed, got {error:?}"),
    };
    collected.debug("the last answer, the map", &answer);
    collected.debug(
        "the last answer, get of the name",
        &answer.get(&secret("A")),
    );
    let values: Vec<&SecretValue> = answer.values().collect();
    collected.debug("the last answer, the list of its values", &values);

    // The file was read: the last fetch gives the canary.
    assert_eq!(answer.len(), 1, "the last answer has one entry");
    assert!(
        answer
            .get(&secret("A"))
            .is_some_and(|value| value.expose() == CANARY),
        "the last fetch does not give the value of the file"
    );
    // So were the files of the other texts: the valid one gave answers with the own value
    // of dev, and the faulty ones gave errors.
    assert!(collected.texts.len() > 200, "too few texts were collected");

    // No collected text holds the canary or a part of it.
    for (what, text) in &collected.texts {
        for needle in NEEDLES {
            assert!(
                !text.contains(needle),
                "case 62: {what} holds {needle:?}, a part of a value of the secrets file: {text:?}"
            );
        }
    }

    // The errors that the texts came from: at least one of each kind that can hold a text.
    let seen = |what: &str, is: fn(&SecretsError) -> bool| {
        assert!(
            collected.errors.iter().any(is),
            "case 62: no call gave SecretsError::{what}"
        );
    };
    seen("FileTooLarge", |error| {
        matches!(error, SecretsError::FileTooLarge { .. })
    });
    seen("NotUtf8", |error| {
        matches!(error, SecretsError::NotUtf8 { .. })
    });
    seen("OpenToOthers", |error| {
        matches!(error, SecretsError::OpenToOthers { .. })
    });
    seen("NotDefined", |error| {
        matches!(error, SecretsError::NotDefined { .. })
    });
    let faults: [(&str, IsFault); 10] = [
        ("NoEquals", |fault| {
            matches!(fault, SecretLineError::NoEquals)
        }),
        ("NotAName", |fault| {
            matches!(fault, SecretLineError::NotAName)
        }),
        ("Duplicate", |fault| {
            matches!(fault, SecretLineError::Duplicate { .. })
        }),
        ("Space", |fault| {
            matches!(fault, SecretLineError::Space { .. })
        }),
        ("Unclosed", |fault| {
            matches!(fault, SecretLineError::Unclosed { .. })
        }),
        ("AfterQuote", |fault| {
            matches!(fault, SecretLineError::AfterQuote { .. })
        }),
        ("Escape", |fault| {
            matches!(fault, SecretLineError::Escape { .. })
        }),
        ("ControlCharacter", |fault| {
            matches!(fault, SecretLineError::ControlCharacter { .. })
        }),
        ("Empty", |fault| {
            matches!(fault, SecretLineError::Empty { .. })
        }),
        ("TooLong", |fault| {
            matches!(fault, SecretLineError::TooLong { .. })
        }),
    ];
    for (what, is) in faults {
        assert!(
            collected.errors.iter().any(|error| match error {
                SecretsError::Line { source, .. } => is(source),
                _ => false,
            }),
            "case 62: no call gave SecretsError::Line with SecretLineError::{what}"
        );
    }

    // The log: the crate writes no record, and no record of anybody holds the canary.
    for (target, text) in listener.records() {
        assert!(
            !target.starts_with("pero_config"),
            "case 62: a log record has the target {target:?}: {text:?}"
        );
        assert!(
            !target.contains("canary") && !text.contains("canary"),
            "case 62: a log record holds the canary: target {target:?}, text {text:?}"
        );
    }
}

#[test]
fn case_63_the_chain_of_every_error_is_one_line_in_lower_case_without_a_full_stop() {
    let case = case_folder();
    case.keyed("prod", "");

    let mut chains: Vec<(String, String)> = Vec::new();
    let mut add = |what: &str, error: Option<SecretsError>| match error {
        Some(error) => chains.push((what.to_owned(), chain(&error))),
        None => panic!("case 63: {what}: expected an error"),
    };

    // One error for each fault of a line, and one for bytes that are not UTF-8.
    let texts: [&[u8]; 10] = [
        b"x\n",
        b"a=x\n",
        b"A=\n",
        b"A=a b\n",
        b"A='x\n",
        b"A='x' y\n",
        // A backslash and the letter n in double quotes.
        b"A=\"\\n\"\n",
        b"A=\x07\n",
        b"A=x\nA=y\n",
        b"\xFF",
    ];
    for (row, bytes) in texts.iter().enumerate() {
        case.secrets("prod", bytes);
        add(&format!("the text {}", row + 1), case.names("prod").err());
    }

    case.secrets("prod", "A=x\n");
    case.mode("prod", 0o644);
    add("the mode 0644", case.names("prod").err());

    case.mode("prod", 0o600);
    add(
        "two names that are not defined",
        case.fetch("prod", &["B", "C"]).err(),
    );

    add("a space that is not there", case.names("nope").err());

    rename(&case.ef_path("prod"), &case.path("secrets/prod.env.away"));
    add("a file that is not there", case.names("prod").err());

    create_folder(&case.ef_path("prod"));
    add("a folder", case.names("prod").err());

    assert_eq!(chains.len(), 15);
    for (what, text) in &chains {
        assert!(
            !has_control(text),
            "case 63: {what}: the chain {text:?} holds a control character"
        );
        assert!(
            text.chars().next().is_some_and(char::is_lowercase),
            "case 63: {what}: the chain {text:?} does not start with a lower-case letter"
        );
        assert!(
            !text.ends_with('.'),
            "case 63: {what}: the chain {text:?} ends with a full stop"
        );
    }
}

/// The list “Any bytes” of the test cases.
fn any_bytes() -> Vec<Vec<u8>> {
    let mut texts: Vec<Vec<u8>> = [
        "\0\0\0",
        "=",
        "==",
        "=\n=\n",
        "'",
        "A='",
        r#"A="\"#,
        r#"A="\""#,
        r#"A="\ü""#,
        "A='ü",
        "A=ü'",
        "ü=ü",
        "\u{feff}",
        "\u{feff}\u{feff}",
    ]
    .into_iter()
    .map(|text| text.as_bytes().to_vec())
    .collect();
    // The first two bytes of a byte order mark.
    texts.push(vec![0xEF, 0xBB]);
    for text in ["export", "export\t", "export export", "\r", "\r\r\n\r"] {
        texts.push(text.as_bytes().to_vec());
    }
    texts.push(vec![b'\n'; 100_000]);
    texts.push(vec![b'='; 100_000]);
    texts.push(format!("A={}", "\"".repeat(100_000)).into_bytes());
    texts.push(format!("A={}", "\\".repeat(100_001)).into_bytes());
    texts.push(vec![0xFF; 10]);
    texts.push("A=\u{d7ff}\u{e000}\u{10ffff}".as_bytes().to_vec());
    texts.push(vec![b'N'; 100_000]);
    texts
}

#[test]
fn case_64_no_bytes_of_a_secrets_file_make_a_call_panic() {
    let case = case_folder();
    case.keyed("prod", "");

    let texts = any_bytes();
    assert_eq!(texts.len(), 27);
    let mut returned = 0;
    for bytes in &texts {
        case.secrets("prod", bytes);
        // Every call returns, with `Ok` or with an error: either is right here. A panic
        // fails the test.
        drop(case.names("prod"));
        returned += 1;
        drop(case.fetch("prod", &["A"]));
        returned += 1;
    }
    assert_eq!(returned, 2 * texts.len());
}
