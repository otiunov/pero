//! Cases 21, 33 and 34: the encoder against the reference of V1 to V4, with generated streams
//! that are divided where it matters: inside characters, inside values and around the border
//! of an entry (specification, V1 to V4, V8, V9, V11; section 8.1).
//!
//! Every time is T0: only the list of (continued, text) is compared.

use std::ops::Range;

use pero_contracts::step_log::{LogStream, MAX_TEXT_LEN};
use pero_wrapper::{LogEncoder, Mask};

use crate::support::{ERR, Line, OUT, Xorshift, entries_of, lines_of, ref_entries, shown, t0};

/// The lines that a new encoder of this mask appends when one stream is pushed in these
/// pieces and then ended.
fn encoded(mask: &Mask, stream: &[u8], pieces: &[Range<usize>]) -> Vec<Line> {
    let mut enc = LogEncoder::new(mask);
    let mut out = Vec::new();
    for piece in pieces {
        enc.push(t0(), OUT, &stream[piece.clone()], &mut out);
    }
    enc.end(t0(), OUT, &mut out);
    lines_of(&out)
}

/// Every text has at most 16 384 bytes and no line feed, and every line has the time T0.
fn check_lines(lines: &[Line], what: &str) {
    for line in lines {
        assert_eq!(line.0, t0(), "{what}");
        assert!(
            line.3.len() <= MAX_TEXT_LEN,
            "{what}: {} bytes",
            line.3.len()
        );
        assert!(!line.3.contains('\n'), "{what}");
    }
}

/// Compares two lists of (continued, text) and shows the first entry that differs.
#[track_caller]
fn assert_entries(actual: &[(bool, String)], expected: &[(bool, String)], what: &str) {
    if actual == expected {
        return;
    }
    let at = actual
        .iter()
        .zip(expected)
        .position(|(a, e)| a != e)
        .unwrap_or(actual.len().min(expected.len()));
    let show = |entry: Option<&(bool, String)>| match entry {
        Some((continued, text)) => format!("({continued}, {})", shown(text.as_bytes())),
        None => "nothing".to_owned(),
    };
    panic!(
        "{what}: {} entries, expected {}; entry {at} is {}, expected {}",
        actual.len(),
        expected.len(),
        show(actual.get(at)),
        show(expected.get(at))
    );
}

#[test]
fn case_021_generated_bytes_become_text_however_they_are_divided() {
    const BYTES: [u8; 12] = [
        0x61, 0x0A, 0xC3, 0xA9, 0xE2, 0x82, 0xAC, 0xF0, 0x9F, 0x98, 0x80, 0xFF,
    ];
    let mut rng = Xorshift::new(0x0121_0021_0000_0001);
    let mask = Mask::default();
    let no_values: [&str; 0] = [];

    for number in 0..5_000 {
        let len = rng.between(0, 11);
        let stream: Vec<u8> = (0..len).map(|_| BYTES[rng.below(BYTES.len())]).collect();
        let expected = ref_entries(&no_values, &stream);

        for j in 0..=len {
            for i in 0..=j {
                let what = format!("stream {number}, {stream:02X?} divided at {i} and {j}");
                let lines = encoded(&mask, &stream, &[0..i, i..j, j..len]);

                check_lines(&lines, &what);
                assert_eq!(lines.len(), entries_of(&lines, OUT).len(), "{what}");
                assert_entries(&entries_of(&lines, OUT), &expected, &what);
            }
        }
    }
}

/// The letters of the values of cases 33 and 34.
const LETTERS: [&str; 4] = ["a", "b", "é", "\n"];

/// The short parts of cases 33 and 34: `a`, `b`, `é`, `€`, a line feed and the byte `FF`.
const SHORT_PARTS: [&[u8]; 6] = [b"a", b"b", "é".as_bytes(), "€".as_bytes(), b"\n", &[0xFF]];

/// The length of `RUN`, which is this many times `x`.
const RUN_LEN: usize = 16_380;

/// The short rounds and the long rounds of cases 33 and 34.
const SHORT_ROUNDS: usize = 2_000;
const LONG_ROUNDS: usize = 200;

/// 0 to 2 values of 1 to 4 letters.
fn generated_values(rng: &mut Xorshift) -> Vec<String> {
    let mut values = Vec::new();
    for _ in 0..rng.between(0, 2) {
        let len = rng.between(1, 4);
        values.push(
            (0..len)
                .map(|_| LETTERS[rng.below(LETTERS.len())])
                .collect(),
        );
    }
    values
}

/// Appends `low` to `high` short parts to the stream.
fn short_parts(rng: &mut Xorshift, low: usize, high: usize, stream: &mut Vec<u8>) {
    for _ in 0..rng.between(low, high) {
        stream.extend_from_slice(SHORT_PARTS[rng.below(SHORT_PARTS.len())]);
    }
}

/// The stream of a short round: 0 to 30 short parts.
fn short_stream(rng: &mut Xorshift) -> Vec<u8> {
    let mut stream = Vec::new();
    short_parts(rng, 0, 30, &mut stream);
    stream
}

/// The stream of a long round, with the two places that divide its pushes.
struct LongStream {
    stream: Vec<u8>,
    /// 4 bytes before the end of the first `RUN`.
    near_the_end_of_run: usize,
    /// The end of the short parts behind the first `RUN`.
    end_of_short_parts: usize,
}

/// The stream of a long round: 0 to 3 short parts, `RUN`, and 2 to 12 short parts; with
/// `twice`, `RUN` and 2 to 12 short parts once more.
fn long_stream(rng: &mut Xorshift, twice: bool) -> LongStream {
    let mut stream = Vec::new();
    short_parts(rng, 0, 3, &mut stream);
    stream.resize(stream.len() + RUN_LEN, b'x');
    let near_the_end_of_run = stream.len() - 4;
    short_parts(rng, 2, 12, &mut stream);
    let end_of_short_parts = stream.len();
    if twice {
        stream.resize(stream.len() + RUN_LEN, b'x');
        short_parts(rng, 2, 12, &mut stream);
    }
    LongStream {
        stream,
        near_the_end_of_run,
        end_of_short_parts,
    }
}

/// The pieces of a long round: one piece that ends 4 bytes before the end of the first
/// `RUN`; from there to the end of the short parts behind that `RUN` in pieces of 1 to 3
/// random bytes; the rest in pieces of 1 to 9 000 random bytes.
fn long_pieces(rng: &mut Xorshift, long: &LongStream) -> Vec<Range<usize>> {
    let mut pieces: Vec<Range<usize>> = std::iter::once(0..long.near_the_end_of_run).collect();
    rng.cut(
        long.near_the_end_of_run..long.end_of_short_parts,
        3,
        &mut pieces,
    );
    rng.cut(
        long.end_of_short_parts..long.stream.len(),
        9_000,
        &mut pieces,
    );
    pieces
}

#[test]
fn case_033_generated_streams_give_the_entries_of_the_reference() {
    let mut rng = Xorshift::new(0x0121_0033_0000_0001);
    let mut pushed = 0;
    let mut longest = 0;

    for number in 0..SHORT_ROUNDS {
        let values = generated_values(&mut rng);
        let stream = short_stream(&mut rng);
        let mask = Mask::new(&values);
        let expected = ref_entries(&values, &stream);

        // Pushed twice: in pieces of 1 to 3 random bytes, and in pieces of 1 to 7.
        for max in [3, 7] {
            let what = format!(
                "short round {number}: {values:?}, {} in pieces of 1 to {max}",
                shown(&stream)
            );
            let mut pieces = Vec::new();
            rng.cut(0..stream.len(), max, &mut pieces);
            let lines = encoded(&mask, &stream, &pieces);

            check_lines(&lines, &what);
            assert_entries(&entries_of(&lines, OUT), &expected, &what);
            pushed += stream.len();
        }
    }

    for number in 0..LONG_ROUNDS {
        let values = generated_values(&mut rng);
        // Every second long round has the second `RUN`.
        let long = long_stream(&mut rng, number % 2 == 1);
        let mask = Mask::new(&values);
        let expected = ref_entries(&values, &long.stream);
        let what = format!("long round {number}: {values:?}");

        let pieces = long_pieces(&mut rng, &long);
        let lines = encoded(&mask, &long.stream, &pieces);

        check_lines(&lines, &what);
        assert_entries(&entries_of(&lines, OUT), &expected, &what);
        pushed += long.stream.len();
        longest = longest.max(long.stream.len());
    }

    // What the case says of its own size: a long stream has at most about 33 000 bytes, and
    // about 5 MB are pushed in all.
    assert!(longest <= 33_000, "{longest}");
    assert!((4_000_000..6_000_000).contains(&pushed), "{pushed}");
}

/// Pushes the two streams into one encoder, each in its pieces, with the calls for the two
/// alternating at random, one draw for each call while both have pieces left; then ends
/// both. Returns the lines.
fn interleaved(
    rng: &mut Xorshift,
    mask: &Mask,
    streams: [(&[u8], &[Range<usize>]); 2],
) -> Vec<Line> {
    const MARKERS: [LogStream; 2] = [OUT, ERR];
    let mut enc = LogEncoder::new(mask);
    let mut out = Vec::new();
    let mut next = [0, 0];
    loop {
        let left = [next[0] < streams[0].1.len(), next[1] < streams[1].1.len()];
        let which = match left {
            [true, true] => rng.below(2),
            [true, false] => 0,
            [false, true] => 1,
            [false, false] => break,
        };
        let (stream, pieces) = streams[which];
        enc.push(
            t0(),
            MARKERS[which],
            &stream[pieces[next[which]].clone()],
            &mut out,
        );
        next[which] += 1;
    }
    enc.end(t0(), OUT, &mut out);
    enc.end(t0(), ERR, &mut out);
    lines_of(&out)
}

#[test]
fn case_034_two_generated_streams_that_alternate_stay_apart() {
    let mut rng = Xorshift::new(0x0121_0034_0000_0001);

    for number in 0..SHORT_ROUNDS {
        let values = generated_values(&mut rng);
        let first = short_stream(&mut rng);
        let second = short_stream(&mut rng);
        let mask = Mask::new(&values);
        let what = format!(
            "short round {number}: {values:?}, {} and {}",
            shown(&first),
            shown(&second)
        );

        // In pieces of 1 to 3 random bytes only.
        let mut first_pieces = Vec::new();
        rng.cut(0..first.len(), 3, &mut first_pieces);
        let mut second_pieces = Vec::new();
        rng.cut(0..second.len(), 3, &mut second_pieces);
        let lines = interleaved(
            &mut rng,
            &mask,
            [(&first, &first_pieces), (&second, &second_pieces)],
        );

        check_lines(&lines, &what);
        assert_entries(
            &entries_of(&lines, OUT),
            &ref_entries(&values, &first),
            &format!("{what}: out"),
        );
        assert_entries(
            &entries_of(&lines, ERR),
            &ref_entries(&values, &second),
            &format!("{what}: err"),
        );
    }

    for number in 0..LONG_ROUNDS {
        let values = generated_values(&mut rng);
        let twice = number % 2 == 1;
        let first = long_stream(&mut rng, twice);
        let second = long_stream(&mut rng, twice);
        let mask = Mask::new(&values);
        let what = format!("long round {number}: {values:?}");

        let first_pieces = long_pieces(&mut rng, &first);
        let second_pieces = long_pieces(&mut rng, &second);
        let lines = interleaved(
            &mut rng,
            &mask,
            [
                (&first.stream, &first_pieces),
                (&second.stream, &second_pieces),
            ],
        );

        check_lines(&lines, &what);
        assert_entries(
            &entries_of(&lines, OUT),
            &ref_entries(&values, &first.stream),
            &format!("{what}: out"),
        );
        assert_entries(
            &entries_of(&lines, ERR),
            &ref_entries(&values, &second.stream),
            &format!("{what}: err"),
        );
    }
}
