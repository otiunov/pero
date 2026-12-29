//! Cases 14 to 20, 22 to 32, 35, 132 and 133: the encoder (specification, V1 to V12, I3, I5,
//! and the tests that 015 F6.8 asks of the writer). The generated cases 21, 33 and 34 are in
//! `encoder_generated`.
//!
//! `Enc` is the `enc` and the one `out` of a case: every call appends to the same `out`, and
//! returns the lines that this call appended.

use pero_contracts::Timestamp;
use pero_contracts::step_log::{LogStream, MAX_TEXT_LEN};
use pero_wrapper::{LogEncoder, Mask};

use crate::support::{ERR, Line, OUT, assert_bytes, line, lines_of, t0, t0_plus};

/// An encoder and the `out` that every call of a case appends to.
struct Enc {
    enc: LogEncoder,
    out: Vec<u8>,
}

impl Enc {
    /// `LogEncoder::new(&mask)` for the mask of these values, and an empty `out`.
    fn new(values: &[&str]) -> Enc {
        Enc {
            enc: LogEncoder::new(&Mask::new(values)),
            out: Vec::new(),
        }
    }

    /// `LogEncoder::new(&Mask::default())`, and an empty `out`.
    fn without_mask() -> Enc {
        Enc {
            enc: LogEncoder::new(&Mask::default()),
            out: Vec::new(),
        }
    }

    /// `enc.push(at, stream, bytes, &mut out)`; returns the lines that the call appended.
    #[track_caller]
    fn push(&mut self, at: Timestamp, stream: LogStream, bytes: &[u8]) -> Vec<Line> {
        let before = self.out.len();
        self.enc.push(at, stream, bytes, &mut self.out);
        lines_of(&self.out[before..])
    }

    /// `enc.end(at, stream, &mut out)`; returns the lines that the call appended.
    #[track_caller]
    fn end(&mut self, at: Timestamp, stream: LogStream) -> Vec<Line> {
        let before = self.out.len();
        self.enc.end(at, stream, &mut self.out);
        lines_of(&self.out[before..])
    }

    /// `enc.cut_off(at, stream, &mut out)`; returns the lines that the call appended.
    #[track_caller]
    fn cut_off(&mut self, at: Timestamp, stream: LogStream) -> Vec<Line> {
        let before = self.out.len();
        self.enc.cut_off(at, stream, &mut self.out);
        lines_of(&self.out[before..])
    }

    /// The lines of the whole `out`.
    #[track_caller]
    fn lines(&self) -> Vec<Line> {
        lines_of(&self.out)
    }
}

/// No line.
const NOTHING: [Line; 0] = [];

#[test]
fn case_014_one_line_is_one_entry_of_35_bytes() {
    let mut enc = Enc::without_mask();

    enc.push(t0(), OUT, b"hello\n");

    assert_eq!(enc.out.len(), 35);
    assert_bytes(&enc.out, b"2026-12-25T03:00:00.000Z out hello\n");
}

#[test]
fn case_015_the_example_of_the_encoder_alone() {
    let mut enc = Enc::new(&["s3cr3t-not-real"]);

    enc.push(t0(), OUT, b"key=s3cr3t-");
    assert_bytes(&enc.out, b"");

    enc.push(t0_plus(2), OUT, b"not-real\nnext");
    assert_bytes(&enc.out, b"2026-12-25T03:00:02.000Z out key=***\n");

    enc.end(t0_plus(3), OUT);
    assert_bytes(
        &enc.out,
        b"2026-12-25T03:00:02.000Z out key=***\n2026-12-25T03:00:03.000Z out next\n",
    );
}

#[test]
fn case_016_an_entry_carries_the_time_of_the_call_that_completed_it() {
    let mut enc = Enc::without_mask();

    assert_eq!(enc.push(t0(), OUT, b"par"), NOTHING);
    enc.push(t0_plus(5), OUT, b"tial\nx\ny");
    enc.end(t0_plus(9), OUT);

    assert_eq!(
        enc.lines(),
        [
            line(t0_plus(5), OUT, false, "partial"),
            line(t0_plus(5), OUT, false, "x"),
            line(t0_plus(9), OUT, false, "y"),
        ]
    );
}

#[test]
fn case_017_the_two_streams_are_apart() {
    // (a) A line.
    let mut enc = Enc::new(&["tok-121-not-real"]);
    enc.push(t0(), OUT, b"ab");
    enc.push(t0(), ERR, b"cd\n");
    enc.push(t0_plus(1), OUT, b"ef\n");
    assert_eq!(
        enc.lines(),
        [
            line(t0(), ERR, false, "cd"),
            line(t0_plus(1), OUT, false, "abef"),
        ]
    );

    // (b) A value in two streams is not one occurrence.
    let mut enc = Enc::new(&["tok-121-not-real"]);
    enc.push(t0(), OUT, b"tok-121-");
    enc.push(t0(), ERR, b"not-real\n");
    enc.end(t0(), OUT);
    enc.end(t0(), ERR);
    assert_eq!(
        enc.lines(),
        [
            line(t0(), ERR, false, "not-real"),
            line(t0(), OUT, false, "tok-121-"),
        ]
    );

    // (c) The bytes of one stream do not complete a character of the other.
    let mut enc = Enc::new(&["tok-121-not-real"]);
    enc.push(t0(), OUT, &[0xE2, 0x82]);
    enc.push(t0(), ERR, &[0xAC, 0x0A]);
    enc.end(t0(), OUT);
    assert_eq!(
        enc.lines(),
        [
            line(t0(), ERR, false, "\u{FFFD}"),
            line(t0(), OUT, false, "\u{FFFD}"),
        ]
    );
}

#[test]
fn case_018_empty_lines_and_calls_that_append_nothing() {
    // (a)
    let mut enc = Enc::without_mask();
    assert_eq!(
        enc.push(t0(), OUT, b"\n\n"),
        [line(t0(), OUT, false, ""), line(t0(), OUT, false, "")]
    );

    // (b)
    let before = enc.out.clone();
    assert_eq!(enc.push(t0(), OUT, b""), NOTHING);
    assert_eq!(enc.out, before);

    // (c)
    let mut enc = Enc::without_mask();
    assert_eq!(enc.end(t0(), OUT), NOTHING);
    assert_eq!(enc.end(t0(), ERR), NOTHING);
    assert_bytes(&enc.out, b"");
}

#[test]
fn case_019_nothing_but_the_line_feed_is_taken_from_a_text() {
    let mut enc = Enc::without_mask();

    let lines = enc.push(t0(), OUT, b"a\r\n  b\t\0\x1b[1m \n\r\n");

    assert_eq!(
        lines,
        [
            line(t0(), OUT, false, "a\r"),
            line(t0(), OUT, false, "  b\t\0\x1b[1m "),
            line(t0(), OUT, false, "\r"),
        ]
    );
}

#[test]
fn case_020_bytes_that_are_not_text_become_the_replacement_character() {
    // (a)
    let mut enc = Enc::without_mask();
    let bytes = b"a\xFFb\n";
    assert_eq!(
        enc.push(t0(), OUT, bytes),
        [line(t0(), OUT, false, "a\u{FFFD}b")]
    );
    assert_eq!(String::from_utf8_lossy(&bytes[..3]), "a\u{FFFD}b");

    // (b) A character in three calls is one character.
    let mut enc = Enc::without_mask();
    assert_eq!(enc.push(t0(), OUT, &[0xE2]), NOTHING);
    assert_eq!(enc.push(t0(), OUT, &[0x82]), NOTHING);
    assert_eq!(
        enc.push(t0(), OUT, &[0xAC, 0x0A]),
        [line(t0(), OUT, false, "€")]
    );
    assert_eq!(String::from_utf8_lossy(&[0xE2, 0x82, 0xAC]), "€");

    // (c) A character that is not complete at the end of its stream.
    let mut enc = Enc::without_mask();
    assert_eq!(enc.push(t0(), OUT, &[0x61, 0xF0, 0x9F]), NOTHING);
    assert_eq!(enc.end(t0(), OUT), [line(t0(), OUT, false, "a\u{FFFD}")]);
    assert_eq!(String::from_utf8_lossy(&[0x61, 0xF0, 0x9F]), "a\u{FFFD}");

    // (d)
    let mut enc = Enc::without_mask();
    assert_eq!(
        enc.push(t0(), OUT, &[0xF0, 0x9F, 0x61, 0xFF, 0xFF, 0x0A]),
        [line(t0(), OUT, false, "\u{FFFD}a\u{FFFD}\u{FFFD}")]
    );
    assert_eq!(
        String::from_utf8_lossy(&[0xF0, 0x9F, 0x61, 0xFF, 0xFF]),
        "\u{FFFD}a\u{FFFD}\u{FFFD}"
    );

    // (e) Bytes that are not valid across two calls.
    let mut enc = Enc::without_mask();
    enc.push(t0(), OUT, &[0xC3]);
    enc.push(t0(), OUT, &[0x28, 0x0A]);
    assert_eq!(enc.lines(), [line(t0(), OUT, false, "\u{FFFD}(")]);
    assert_eq!(String::from_utf8_lossy(&[0xC3, 0x28]), "\u{FFFD}(");
}

#[test]
fn case_022_a_line_of_exactly_one_entry_is_not_followed_by_an_empty_one() {
    let mut enc = Enc::without_mask();
    let text = "x".repeat(MAX_TEXT_LEN);
    assert_eq!(text.len(), 16_384);

    assert_eq!(enc.push(t0(), OUT, text.as_bytes()), NOTHING);
    assert_eq!(
        enc.push(t0_plus(1), OUT, b"\n"),
        [line(t0_plus(1), OUT, false, &text)]
    );
    assert_eq!(enc.end(t0_plus(2), OUT), NOTHING);
}

#[test]
fn case_023_an_entry_is_written_when_the_first_character_that_does_not_fit_arrives() {
    let mut enc = Enc::without_mask();
    let text = "x".repeat(16_384);

    assert_eq!(enc.push(t0(), OUT, text.as_bytes()), NOTHING);
    assert_eq!(
        enc.push(t0_plus(1), OUT, b"y"),
        [line(t0_plus(1), OUT, false, &text)]
    );
    assert_eq!(
        enc.push(t0_plus(2), OUT, b"\n"),
        [line(t0_plus(2), OUT, true, "y")]
    );
}

#[test]
fn case_024_no_character_is_cut_at_the_border_of_an_entry() {
    let mut enc = Enc::without_mask();
    let xs = "x".repeat(16_383);
    let bytes = format!("{xs}€€\n");

    let lines = enc.push(t0(), OUT, bytes.as_bytes());

    assert_eq!(
        lines,
        [line(t0(), OUT, false, &xs), line(t0(), OUT, true, "€€")]
    );
}

#[test]
fn case_025_a_long_line_in_two_calls_and_its_end() {
    let mut enc = Enc::without_mask();
    let zs = vec![b'z'; 20_000];

    let first = enc.push(t0(), OUT, &zs);
    let second = enc.push(t0_plus(1), OUT, &zs);
    let third = enc.end(t0_plus(2), OUT);

    assert_eq!(first, [line(t0(), OUT, false, &"z".repeat(16_384))]);
    assert_eq!(second, [line(t0_plus(1), OUT, true, &"z".repeat(16_384))]);
    assert_eq!(third, [line(t0_plus(2), OUT, true, &"z".repeat(7_232))]);
}

#[test]
fn case_026_after_end_the_stream_begins_again() {
    let mut enc = Enc::without_mask();

    enc.push(t0(), OUT, b"tail");
    enc.end(t0_plus(1), OUT);
    enc.push(t0_plus(2), OUT, b"new\n");

    assert_eq!(
        enc.lines(),
        [
            line(t0_plus(1), OUT, false, "tail"),
            line(t0_plus(2), OUT, false, "new"),
        ]
    );
}

#[test]
fn case_027_a_value_across_the_cut_of_two_entries_is_masked() {
    let value = "s3cr3t-not-real";
    assert_eq!(value.len(), 15);
    let xs = "x".repeat(16_379);
    let bytes = format!("{xs}{value}tail\n").into_bytes();
    assert_eq!(bytes.len(), 16_399);
    let expected = [
        line(t0(), OUT, false, &format!("{xs}***ta")),
        line(t0(), OUT, true, "il"),
    ];
    assert_eq!(expected[0].3.len(), 16_384);

    // In one call.
    let mut enc = Enc::new(&[value]);
    enc.push(t0(), OUT, &bytes);
    let mut all = vec![enc.lines()];

    // In two calls, divided at every position from 16 370 to 16 398.
    for cut in 16_370..=16_398 {
        let mut enc = Enc::new(&[value]);
        enc.push(t0(), OUT, &bytes[..cut]);
        enc.push(t0(), OUT, &bytes[cut..]);
        all.push(enc.lines());
    }

    assert_eq!(all.len(), 30);
    for lines in all {
        assert_eq!(lines, expected);
        let joined: String = lines.iter().map(|line| line.3.as_str()).collect();
        assert!(!joined.contains("s3cr3t"));
    }
}

#[test]
fn case_028_a_value_in_two_reads_is_masked() {
    let value = "tok-121-not-real";
    assert_eq!(value.len(), 16);

    for i in 1..=15 {
        let mut enc = Enc::new(&[value]);

        let first = [b"a ", &value.as_bytes()[..i]].concat();
        assert_eq!(enc.push(t0(), OUT, &first), NOTHING, "divided at {i}");

        let second = [&value.as_bytes()[i..], b" b\n"].concat();
        assert_eq!(
            enc.push(t0_plus(1), OUT, &second),
            [line(t0_plus(1), OUT, false, "a *** b")],
            "divided at {i}"
        );
    }
}

#[test]
fn case_029_a_value_with_a_line_feed_is_masked() {
    let value = "first-not-real\nsecond-not-real";
    let bytes = format!("x\n{value}\ny\n").into_bytes();
    let expected = [
        line(t0(), OUT, false, "x"),
        line(t0(), OUT, false, "***"),
        line(t0(), OUT, false, "y"),
    ];

    // In one call.
    let mut enc = Enc::new(&[value]);
    enc.push(t0(), OUT, &bytes);
    assert_eq!(enc.lines(), expected);

    // With one byte per call.
    let mut enc = Enc::new(&[value]);
    for byte in &bytes {
        enc.push(t0(), OUT, &[*byte]);
    }
    assert_eq!(enc.lines(), expected);
}

#[test]
fn case_030_the_end_of_a_stream_that_looks_like_the_beginning_of_a_value() {
    let mut enc = Enc::new(&["tok-121-not-real"]);

    assert_eq!(enc.push(t0(), OUT, b"last tok-121-not-re"), NOTHING);
    // No value began there: the stream has ended, and nobody completed it.
    assert_eq!(
        enc.end(t0_plus(1), OUT),
        [line(t0_plus(1), OUT, false, "last tok-121-not-re")]
    );
}

#[test]
fn case_031_a_line_feed_that_may_begin_a_value_is_held_back() {
    let mut enc = Enc::new(&["\nX-not-real"]);

    // The line feed may begin the value and is held back.
    assert_eq!(enc.push(t0(), OUT, b"done\n"), NOTHING);
    assert_eq!(
        enc.push(t0_plus(1), OUT, b"more\n"),
        [line(t0_plus(1), OUT, false, "done")]
    );
    assert_eq!(enc.push(t0_plus(2), OUT, b"X-not-real!\n"), NOTHING);
    assert_eq!(
        enc.end(t0_plus(3), OUT),
        [line(t0_plus(3), OUT, false, "more***!")]
    );
}

#[test]
fn case_032_what_out_held_before_stays_in_front() {
    let mut enc = Enc::without_mask();
    enc.out.extend_from_slice(b"xyz");

    enc.enc.push(t0(), OUT, b"a\nb\nc\n", &mut enc.out);

    assert!(enc.out.starts_with(b"xyz"), "{:?}", enc.out);
    assert_eq!(
        lines_of(&enc.out[3..]),
        [
            line(t0(), OUT, false, "a"),
            line(t0(), OUT, false, "b"),
            line(t0(), OUT, false, "c"),
        ]
    );
}

#[test]
fn case_035_debug_of_the_encoder_shows_no_value_and_no_byte() {
    let mut enc = Enc::new(&["tok-121-not-real"]);
    enc.push(t0(), OUT, b"output-bytes tok-121-");

    let texts = [format!("{:?}", enc.enc), format!("{:#?}", enc.enc)];
    for text in &texts {
        for secret in ["tok-121", "not-real", "output-bytes"] {
            assert!(!text.contains(secret), "{secret:?} is in {text:?}");
        }
    }
}

#[test]
fn case_132_a_stream_that_is_cut_off() {
    // (a) The held bytes are dropped, and the stream begins anew.
    let mut enc = Enc::new(&["tok-121-not-real"]);
    assert_eq!(enc.push(t0(), OUT, b"last tok-121-not-re"), NOTHING);
    assert_eq!(
        enc.cut_off(t0_plus(1), OUT),
        [line(t0_plus(1), OUT, false, "last ")]
    );
    assert_eq!(
        enc.push(t0_plus(2), OUT, b"al\n"),
        [line(t0_plus(2), OUT, false, "al")]
    );

    // (b) The character that is not complete is dropped, and there is no U+FFFD.
    let mut enc = Enc::without_mask();
    enc.push(t0(), OUT, &[0x61, 0xE2, 0x82]);
    enc.cut_off(t0_plus(1), OUT);
    assert_eq!(enc.lines(), [line(t0_plus(1), OUT, false, "a")]);

    // (c) Nothing is left to append.
    let mut enc = Enc::without_mask();
    assert_eq!(
        enc.push(t0(), OUT, b"done\n"),
        [line(t0(), OUT, false, "done")]
    );
    assert_eq!(enc.cut_off(t0_plus(1), OUT), NOTHING);
    let mut enc = Enc::without_mask();
    assert_eq!(enc.cut_off(t0(), OUT), NOTHING);
    assert_eq!(enc.cut_off(t0(), ERR), NOTHING);
    assert_bytes(&enc.out, b"");

    // (d) The value is not in the line, and neither is `***`.
    let mut enc = Enc::new(&["s3cr3t-not-real"]);
    enc.push(t0(), OUT, b"key=s3cr3t-not-real");
    enc.cut_off(t0_plus(1), OUT);
    assert_eq!(enc.lines(), [line(t0_plus(1), OUT, false, "key=")]);

    // (e) What is left of a line that was cut into entries is continued.
    let mut enc = Enc::without_mask();
    let bytes = format!("{}y", "x".repeat(16_384));
    assert_eq!(
        enc.push(t0(), OUT, bytes.as_bytes()),
        [line(t0(), OUT, false, &"x".repeat(16_384))]
    );
    assert_eq!(
        enc.cut_off(t0_plus(1), OUT),
        [line(t0_plus(1), OUT, true, "y")]
    );

    // (f) The `cut_off` of one stream leaves the other as it is, and `end` writes what
    // `cut_off` drops.
    let mut enc = Enc::new(&["tok-121-not-real"]);
    enc.push(t0(), OUT, b"o tok-");
    enc.push(t0(), ERR, b"e tok-");
    enc.cut_off(t0_plus(1), OUT);
    enc.end(t0_plus(2), ERR);
    assert_eq!(
        enc.lines(),
        [
            line(t0_plus(1), OUT, false, "o "),
            line(t0_plus(2), ERR, false, "e tok-"),
        ]
    );

    // (g) The held `é` and the bytes of the `€` that is not complete are dropped.
    let mut enc = Enc::new(&["é€"]);
    enc.push(t0(), OUT, &[0x78, 0xC3, 0xA9, 0xE2, 0x82]);
    enc.cut_off(t0_plus(1), OUT);
    assert_eq!(enc.lines(), [line(t0_plus(1), OUT, false, "x")]);
}

#[test]
fn case_133_a_value_of_wide_characters_is_masked_at_every_pair_of_cuts() {
    let value = "clé-€-not-real";
    assert_eq!(value.len(), 17);
    let stream = format!("a {value} b\n").into_bytes();
    assert_eq!(stream.len(), 22);

    let mut pairs = 0;
    for j in 0..=22 {
        for i in 0..=j {
            let mut enc = Enc::new(&[value]);
            enc.push(t0(), OUT, &stream[..i]);
            enc.push(t0(), OUT, &stream[i..j]);
            enc.push(t0(), OUT, &stream[j..]);
            enc.end(t0(), OUT);

            assert_eq!(
                enc.lines(),
                [line(t0(), OUT, false, "a *** b")],
                "divided at {i} and {j}"
            );
            pairs += 1;
        }
    }
    assert_eq!(pairs, 276);
}
