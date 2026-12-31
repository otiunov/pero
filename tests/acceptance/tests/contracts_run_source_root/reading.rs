//! Cases 10 to 24: reading a run context (specification, R1 to R11).
//!
//! `invalid` is “`Invalid("run context")`” of the test cases: the variant `Invalid`, the kind
//! `run context`, and an error that has a source. No case compares the message of an error:
//! the specification fixes none for this type.

use pero_contracts::FormatVersionError;
use pero_contracts::state::{RunContext, RunState, RunStatus, StateFile};
use serde_json::{Value, json};

use crate::built::{c3_line_with, x3_line, x3_text};
use crate::examples::{c3, e1, nine_values, ten_texts, x1, x2, x3};
use crate::support::{
    RUN_CONTEXT, RUN_STATE, bytes, invalid, invalid_of, json as document, line, read, replaced,
    shown, unsupported, with, without, written,
};
use crate::values::{
    C1, C3_LINE, E1, MEMBER, NEAR_NAMES, T3, X1, X1_ROOT, X2_LINE, X2_MEMBER, X2_ROOT, X2F, X2M,
    X2N, X2W, X3A, X3A_MEMBER,
};

#[test]
fn case_10_a_context_without_the_member_reads_with_none() {
    // A context that was written before this task reads as the value it read as before.
    let from_e1 = read(E1.as_bytes());
    assert_eq!(from_e1.source_root, None);
    assert_eq!(from_e1, e1());

    let from_c3 = read(C3_LINE.as_bytes());
    assert_eq!(from_c3.source_root, None);
    assert_eq!(from_c3, c3());

    let cut = without(X1, MEMBER);
    assert!(cut.get(MEMBER).is_none());
    assert_eq!(read(&bytes(&cut)), e1());
}

#[test]
fn case_11_null_reads_as_no_member() {
    assert_eq!(X2N.len(), 468, "X2N of the test cases");
    assert_eq!(replaced(X2_LINE, X2_MEMBER, r#""source_root":null"#), X2N);

    let from_x2n = read(X2N.as_bytes());
    assert_eq!(from_x2n.source_root, None);
    assert_eq!(from_x2n, c3());

    let x1_with_null = with(X1, MEMBER, Value::Null);
    assert!(x1_with_null[MEMBER].is_null());
    assert_eq!(read(&bytes(&x1_with_null)), e1());

    let e1_with_null = with(E1, MEMBER, Value::Null);
    assert!(e1_with_null.get(MEMBER).is_some_and(Value::is_null));
    assert_eq!(read(&bytes(&e1_with_null)), e1());
}

#[test]
fn case_12_the_member_reads_in_every_layout_of_the_text() {
    let with_carriage_returns = X1.replace('\n', "\r\n");
    assert_eq!(
        with_carriage_returns.matches("\r\n").count(),
        X1.matches('\n').count()
    );
    assert_eq!(
        with_carriage_returns.len(),
        X1.len() + X1.matches('\n').count()
    );

    let Some(without_last_byte) = X1.strip_suffix('\n') else {
        panic!("the text of X1 has no final line feed");
    };
    assert_eq!(without_last_byte.len(), 801);

    let inputs: [(&str, &str, RunContext); 4] = [
        ("the text of X1", X1, x1()),
        ("the line of X2", X2_LINE, x2()),
        (
            "the text of X1 with carriage returns",
            with_carriage_returns.as_str(),
            x1(),
        ),
        (
            "the text of X1 without its last byte",
            without_last_byte,
            x1(),
        ),
    ];
    for (name, input, expected) in inputs {
        let value = read(input.as_bytes());
        assert!(value.source_root.is_some(), "{name}");
        assert_eq!(value, expected, "{name}");
    }
    assert_eq!(read(X1.as_bytes()).source_root.as_deref(), Some(X1_ROOT));
    assert_eq!(
        read(X2_LINE.as_bytes()).source_root.as_deref(),
        Some(X2_ROOT)
    );
}

#[test]
fn case_13_the_member_reads_wherever_it_stands_and_is_written_last_again() {
    assert_eq!(X2F.len(), 488, "X2F of the test cases");
    assert_eq!(X2M.len(), 488, "X2M of the test cases");
    assert!(X2F.starts_with(r#"{"source_root":"/home/alice/src/portal","format":1,"#));
    assert!(X2M.contains(r#"15ad","source_root":"/home/alice/src/portal","trigger":"#));
    // Both hold the members of X2, in another order.
    assert_eq!(document(X2F), document(X2_LINE));
    assert_eq!(document(X2M), document(X2_LINE));

    let first = read(X2F.as_bytes());
    assert_eq!(first, x2());
    let middle = read(X2M.as_bytes());
    assert_eq!(middle, x2());

    assert_eq!(line("what X2F reads as", &first), X2_LINE);
}

#[test]
fn case_14_every_text_is_taken_as_it_is() {
    let texts = ten_texts();
    assert_eq!(texts.len(), 10);
    assert_eq!(texts[9].chars().count(), 100_001);

    for text in &texts {
        let name = format!("C3 with {:?} for the member", shown(text.as_bytes()));
        let input = bytes(&with(C3_LINE, MEMBER, json!(text)));

        let value = read(&input);
        assert_eq!(value.source_root.as_deref(), Some(text.as_str()), "{name}");
        let mut expected = c3();
        expected.source_root = Some(text.clone());
        assert_eq!(value, expected, "{name}");

        let again = read(written(&name, &value).as_bytes());
        assert_eq!(again.source_root.as_deref(), Some(text.as_str()), "{name}");
        assert_eq!(again, value, "{name}");
    }
}

#[test]
fn case_15_the_text_t3_reads_from_its_escapes_and_from_its_characters() {
    assert_eq!(T3.chars().count(), 30, "T3 of the specification");
    assert_eq!(T3.len(), 39, "T3 of the specification");
    assert_eq!(
        X3A_MEMBER.len(),
        80,
        "the member of X3A of the specification"
    );
    assert_eq!(X3A.len(), 530, "X3A of the test cases");
    assert_eq!(c3_line_with(X3A_MEMBER), X3A);
    assert!(X3A.is_ascii());

    let x3_line = x3_line();
    assert_eq!(x3_line.len(), 514);
    let x3_text = x3_text();
    assert_eq!(x3_text.len(), 615);

    let inputs: [(&str, &str); 3] = [
        ("X3A", X3A),
        ("the line of X3", x3_line.as_str()),
        ("the text of X3", x3_text.as_str()),
    ];
    for (name, input) in inputs {
        let value = read(input.as_bytes());
        assert_eq!(value.source_root.as_deref(), Some(T3), "{name}");
        assert_eq!(value, x3(), "{name}");
    }
}

#[test]
fn case_16_a_value_that_is_neither_a_string_nor_null_is_an_error() {
    assert_eq!(X2W.len(), 465, "X2W of the test cases");
    assert_eq!(replaced(X2_LINE, X2_MEMBER, r#""source_root":5"#), X2W);

    let values = nine_values();
    assert_eq!(values.len(), 9);

    let mut refused = 0;
    for value in values {
        // X1 with the value for the member, through `from_json`.
        let in_x1 = with(X1, MEMBER, value.clone());
        assert_eq!(in_x1[MEMBER], value);
        invalid(&bytes(&in_x1));

        // X2 with the value for the member, read as a value.
        let in_x2 = with(X2_LINE, MEMBER, value.clone());
        assert_eq!(in_x2[MEMBER], value);
        if let Ok(read) = serde_json::from_value::<RunContext>(in_x2) {
            panic!("a run context with source_root set to {value} was read as {read:?}");
        }
        refused += 1;
    }
    assert_eq!(refused, 9);

    invalid(X2W.as_bytes());
}

#[test]
fn case_17_a_string_that_is_no_text_is_an_error() {
    // The escape of a lone surrogate: the six characters `\ud800`.
    let escape = r"\ud800";
    assert_eq!(escape.len(), 6);
    let lone_surrogate = replaced(X2_LINE, X2_ROOT, escape);
    assert!(lone_surrogate.ends_with(r#""vars":{},"source_root":"\ud800"}"#));
    invalid(lone_surrogate.as_bytes());

    // A byte that is not UTF-8 inside the string: the `h` of `/home`.
    let mut not_utf8 = X2_LINE.as_bytes().to_vec();
    let Some(at) = X2_LINE.find("/home") else {
        panic!("the line of X2 has no /home");
    };
    assert_eq!(X2_LINE.matches("/home").count(), 1);
    assert_eq!(not_utf8[at + 1], b'h');
    not_utf8[at + 1] = 0xFF;
    assert_eq!(not_utf8.len(), X2_LINE.len());
    assert!(std::str::from_utf8(&not_utf8).is_err());
    invalid(&not_utf8);
}

#[test]
fn case_18_the_member_twice_is_invalid() {
    let twice = replaced(
        X2_LINE,
        X2_MEMBER,
        r#""source_root":"/home/alice/src/portal","source_root":"/home/alice/src/portal""#,
    );
    assert_eq!(twice.matches(MEMBER).count(), 2);
    invalid(twice.as_bytes());

    let null_first = replaced(
        X2_LINE,
        X2_MEMBER,
        r#""source_root":null,"source_root":"/home/alice/src/portal""#,
    );
    assert_eq!(null_first.matches(MEMBER).count(), 2);
    invalid(null_first.as_bytes());

    // The text of X1 with the line of the member written twice, the first with a comma at its
    // end.
    let member_line = "  \"source_root\": \"/srv/pero/spaces/team/portal\"\n";
    let two_lines = replaced(
        X1,
        member_line,
        "  \"source_root\": \"/srv/pero/spaces/team/portal\",\n  \"source_root\": \"/srv/pero/spaces/team/portal\"\n",
    );
    assert_eq!(two_lines.matches(MEMBER).count(), 2);
    assert_eq!(two_lines.len(), X1.len() + member_line.len() + 1);
    invalid(two_lines.as_bytes());
}

#[test]
fn case_19_a_member_with_a_near_name_is_invalid() {
    assert_eq!(
        NEAR_NAMES,
        [
            "sourceRoot",
            "source",
            "source_roots",
            "root",
            "source_file",
            "workdir"
        ]
    );

    let mut inputs = 0;
    for name in NEAR_NAMES {
        // X1, which has `source_root`, with the member.
        let in_x1 = with(X1, name, json!("/srv/pero/spaces/team/portal"));
        assert_eq!(in_x1[MEMBER], "/srv/pero/spaces/team/portal");
        invalid(&bytes(&in_x1));
        // E1, which has no `source_root`, with the member: a near name that was read as
        // another name of the member would be refused in X1 as the member twice.
        let in_e1 = with(E1, name, json!("/srv/pero/spaces/team/portal"));
        assert!(in_e1.get(MEMBER).is_none());
        invalid(&bytes(&in_e1));
        inputs += 2;
    }
    assert_eq!(inputs, 12);
}

#[test]
fn case_20_the_member_has_one_place() {
    // C1, a run state, reads.
    let state = match RunState::from_json(C1.as_bytes()) {
        Ok(state) => state,
        Err(error) => panic!("C1 was not read: {error:?}"),
    };
    assert_eq!(state.status, RunStatus::Queued);
    assert_eq!(state.run_id, c3().run_id);
    assert_eq!(state.ended_at, None);
    assert!(state.requests.is_empty());
    assert_eq!(serde_json::to_string(&state).unwrap(), C1);

    // The member is unknown in a run state.
    let in_state = with(C1, MEMBER, json!("/srv/pero/spaces/team/portal"));
    invalid_of::<RunState>(RUN_STATE, &bytes(&in_state));

    // And inside `trigger` of a context.
    let in_trigger = replaced(
        X2_LINE,
        r#""trigger":{"kind":"manual"}"#,
        r#""trigger":{"kind":"manual","source_root":"/x"}"#,
    );
    assert_eq!(in_trigger.matches(MEMBER).count(), 2);
    invalid(in_trigger.as_bytes());
}

#[test]
fn case_21_the_format_is_read_before_the_member() {
    // X1 with `format` set to 2.
    assert_eq!(
        unsupported(&bytes(&with(X1, "format", json!(2)))),
        (
            RUN_CONTEXT,
            FormatVersionError::Unsupported {
                found: 2,
                newest: 1
            }
        )
    );

    // A newer format, whatever the member holds.
    unsupported(br#"{"format":2,"source_root":5}"#);

    // X1 with `format` set to 0.
    invalid(&bytes(&with(X1, "format", json!(0))));
}

#[test]
fn case_22_reading_returns_for_every_cut_text() {
    assert_eq!(X1.len(), 802, "the text of X1 of the specification");
    let whole = X1.as_bytes();

    // Every length from 0 to 800: a prefix that is shorter than the text without its final
    // line feed.
    let mut errors = 0;
    for length in 0..=800 {
        assert!(
            RunContext::from_json(&whole[..length]).is_err(),
            "a run context was read from the first {length} bytes of the text of X1"
        );
        errors += 1;
    }
    assert_eq!(errors, 801);

    // The first 801 bytes: the text without its final line feed.
    assert_eq!(whole[801], b'\n');
    assert_eq!(read(&whole[..801]), x1());
}

#[test]
fn case_23_reading_returns_for_a_deep_value_of_the_member() {
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    let nested = replaced(X1, r#""/srv/pero/spaces/team/portal""#, &deep);
    assert_eq!(nested.len(), X1.len() - 30 + 200_000);
    invalid(nested.as_bytes());
}

#[test]
fn case_24_round_trips_both_ways() {
    // A value, written and read, with `to_json` and with `serde_json`.
    let values = [
        ("E1", e1()),
        ("X1", x1()),
        ("C3", c3()),
        ("X2", x2()),
        ("X3", x3()),
    ];
    let mut round_trips = 0;
    for (name, value) in &values {
        assert_eq!(&read(written(name, value).as_bytes()), value, "{name}");
        round_trips += 1;

        let read_back: RunContext = match serde_json::from_str(&line(name, value)) {
            Ok(read_back) => read_back,
            Err(error) => panic!("the line of {name} was not read: {error}"),
        };
        assert_eq!(&read_back, value, "{name}");
        round_trips += 1;
    }
    assert_eq!(round_trips, 10);

    // A text, read and written: a context written before this task is written back as it was.
    for (name, text) in [("E1", E1), ("X1", X1)] {
        let value = read(text.as_bytes());
        assert_eq!(
            written(name, &value).as_bytes(),
            text.as_bytes(),
            "the text of {name}"
        );
    }

    // A line, read and written with `serde_json`.
    for (name, text) in [("C3", C3_LINE), ("X2", X2_LINE)] {
        let value: RunContext = match serde_json::from_str(text) {
            Ok(value) => value,
            Err(error) => panic!("the line of {name} was not read: {error}"),
        };
        assert_eq!(line(name, &value), text, "the line of {name}");
    }
}
