//! The mask: case 93 of 121-wrapper-logs, and the references that the tests of the encoder
//! share. No process, no sender.

use crate::{MASK_TEXT, Mask};

/// The generator of the generated tests: xorshift on 64 bits. Every run draws the same.
pub(super) struct Xorshift(pub(super) u64);

impl Xorshift {
    pub(super) fn draw(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number below `n`.
    pub(super) fn below(&mut self, n: usize) -> usize {
        usize::try_from((self.draw() >> 32) % u64::try_from(n).unwrap()).unwrap()
    }

    /// A number from `low` to `high`.
    pub(super) fn between(&mut self, low: usize, high: usize) -> usize {
        low + self.below(high - low + 1)
    }

    /// Divides `bytes` into pieces of 1 to `longest` bytes.
    pub(super) fn pieces<'a>(&mut self, bytes: &'a [u8], longest: usize) -> Vec<&'a [u8]> {
        let mut pieces = Vec::new();
        let mut rest = bytes;
        while !rest.is_empty() {
            let (piece, tail) = rest.split_at(self.between(1, longest).min(rest.len()));
            pieces.push(piece);
            rest = tail;
        }
        pieces
    }
}

/// M2, in the plainest way: a flag per byte that lies inside a place where the stream
/// holds a value.
pub(super) fn ref_flags(values: &[&[u8]], stream: &[u8]) -> Vec<bool> {
    let mut flags = vec![false; stream.len()];
    for value in values.iter().filter(|value| !value.is_empty()) {
        for start in 0..stream.len() {
            if stream[start..].starts_with(value) {
                flags[start..start + value.len()].fill(true);
            }
        }
    }
    flags
}

/// The first `len` bytes of `stream` with every longest run of flagged bytes replaced.
fn ref_replace(stream: &[u8], flags: &[bool], len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut in_run = false;
    for at in 0..len {
        if flags[at] {
            if !in_run {
                out.extend_from_slice(MASK_TEXT.as_bytes());
            }
            in_run = true;
        } else {
            in_run = false;
            out.push(stream[at]);
        }
    }
    out
}

pub(super) fn ref_mask(values: &[&[u8]], stream: &[u8]) -> Vec<u8> {
    ref_replace(stream, &ref_flags(values, stream), stream.len())
}

/// M5: the length of the longest end of `stream` that is a beginning of a value.
pub(super) fn ref_held(values: &[&[u8]], stream: &[u8]) -> usize {
    (0..=stream.len())
        .rev()
        .find(|&len| {
            len > 0
                && values
                    .iter()
                    .any(|value| value.starts_with(&stream[stream.len() - len..]))
        })
        .unwrap_or(0)
}

/// M6: what a stream that is cut off has appended.
pub(super) fn ref_cut_off(values: &[&[u8]], stream: &[u8]) -> Vec<u8> {
    let kept = stream.len() - ref_held(values, stream);
    ref_replace(stream, &ref_flags(values, stream), kept)
}

fn mask_of(values: &[&[u8]]) -> Mask {
    Mask::new(
        values
            .iter()
            .map(|value| std::str::from_utf8(value).unwrap()),
    )
}

fn masked(values: &[&[u8]], pieces: &[&[u8]]) -> Vec<u8> {
    let mut stream = mask_of(values).stream();
    let mut out = Vec::new();
    for piece in pieces {
        stream.push(piece, &mut out);
    }
    stream.finish(&mut out);
    out
}

/// One generated round: values and a stream over a small alphabet.
pub(super) fn round(generator: &mut Xorshift) -> (Vec<Vec<u8>>, Vec<u8>) {
    const ALPHABETS: [&[&str]; 3] = [
        &["a", "b"],
        &["a", "b", "c", "\n"],
        &["a", "é", "€", "*", "b"],
    ];
    let alphabet = ALPHABETS[generator.below(3)];
    let letters = |generator: &mut Xorshift, count: usize| -> Vec<u8> {
        let mut text = Vec::new();
        for _ in 0..count {
            text.extend_from_slice(alphabet[generator.below(alphabet.len())].as_bytes());
        }
        text
    };
    let mut values = Vec::new();
    for _ in 0..generator.between(1, 4) {
        let count = generator.between(1, 5);
        values.push(letters(generator, count));
    }
    let count = generator.between(0, 23);
    let stream = letters(generator, count);
    (values, stream)
}

fn slices(values: &[Vec<u8>]) -> Vec<&[u8]> {
    values.iter().map(Vec::as_slice).collect()
}

/// Case 93, the table of M3.
#[test]
fn the_table_of_the_definition() {
    let rows: [(&[&str], &str, &str); 9] = [
        (&["abc", "bcd"], "xabcdy", "x***y"),
        (&["abc", "b"], "abc b ab", "*** *** a***"),
        (&["aa"], "aaaaa", "***"),
        (&["ab"], "abab ab", "*** ***"),
        (&["b", "abc"], "abd abc", "a***d ***"),
        (&["x"], "xxx-x", "***-***"),
        (&["a\nb"], "xa\nby", "x***y"),
        (&["a*"], "aXa*", "aX***"),
        (&[""], "abc", "abc"),
    ];
    for (values, stream, expected) in rows {
        let values: Vec<&[u8]> = values.iter().map(|value| value.as_bytes()).collect();
        let stream = stream.as_bytes();
        assert_eq!(masked(&values, &[stream]), expected.as_bytes());
        assert_eq!(ref_mask(&values, stream), expected.as_bytes());
        let bytes: Vec<&[u8]> = stream.chunks(1).collect();
        assert_eq!(masked(&values, &bytes), expected.as_bytes());
    }
}

/// Case 93, generated against the definition (M2, M4, M5).
#[test]
fn generated_streams_equal_the_definition_however_they_are_divided() {
    let mut generator = Xorshift(0x0121_0093_0000_0001);
    for _ in 0..5_000 {
        let (values, stream) = round(&mut generator);
        let values = slices(&values);
        let expected = ref_mask(&values, &stream);
        let mask = mask_of(&values);
        for at in 0..=stream.len() {
            assert_eq!(
                masked(&values, &[&stream[..at], &stream[at..]]),
                expected,
                "{values:?} {stream:?} divided at {at}"
            );
        }
        let mut masking = mask.stream();
        let mut out = Vec::new();
        let mut pushed = 0;
        for piece in generator.pieces(&stream, 7) {
            let before = out.len();
            masking.push(piece, &mut out);
            pushed += piece.len();
            assert_eq!(masking.held(), ref_held(&values, &stream[..pushed]));
            assert!(masking.held() <= mask.longest());
            // M7: what was appended is never taken back, and only settled bytes are out.
            assert!(out.len() >= before);
        }
        masking.finish(&mut out);
        assert_eq!(masking.held(), 0);
        assert_eq!(out, expected);
    }
}

/// Case 93, `cut_off` at every position (M6).
#[test]
fn generated_streams_cut_off_at_every_position() {
    let mut generator = Xorshift(0x0121_0093_0000_0002);
    for _ in 0..5_000 {
        let (values, stream) = round(&mut generator);
        let values = slices(&values);
        let whole = ref_flags(&values, &stream);
        for at in 0..=stream.len() {
            let mut masking = mask_of(&values).stream();
            let mut out = Vec::new();
            for piece in generator.pieces(&stream[..at], 7) {
                masking.push(piece, &mut out);
            }
            let held = masking.held();
            assert_eq!(held, ref_held(&values, &stream[..at]));
            masking.cut_off();
            assert_eq!(masking.held(), 0);
            assert_eq!(out, ref_cut_off(&values, &stream[..at]));
            // No byte of an occurrence that the writer went on to complete is out as it is.
            assert_eq!(out, ref_replace(&stream, &whole, at - held));

            // The next push begins a new stream.
            let mut rest = Vec::new();
            masking.push(&stream[at..], &mut rest);
            masking.finish(&mut rest);
            assert_eq!(rest, ref_mask(&values, &stream[at..]));
        }
    }
}

/// M6, the case that the acceptance test author passed on: a stream that ended inside a
/// covered run leaves no open run behind. The next stream on the same value gets a
/// replacement of its own.
#[test]
fn finish_ends_the_run_and_the_next_stream_gets_its_own_replacement() {
    let mut masking = Mask::new(["ab"]).stream();
    let mut out = Vec::new();
    masking.push(b"ab", &mut out);
    assert_eq!(out, b"");
    masking.finish(&mut out);
    assert_eq!(out, b"***");
    masking.push(b"ab", &mut out);
    masking.finish(&mut out);
    assert_eq!(out, b"******");

    // The same after a run whose replacement was written before the end.
    let mut masking = Mask::new(["aa"]).stream();
    let mut out = Vec::new();
    masking.push(b"aaa", &mut out);
    assert_eq!(out, b"***");
    masking.finish(&mut out);
    masking.push(b"aa", &mut out);
    masking.finish(&mut out);
    assert_eq!(out, b"******");

    // And after `cut_off`: the run of the stream that was cut off is not the run of the next.
    let mut masking = Mask::new(["aa"]).stream();
    let mut out = Vec::new();
    masking.push(b"aaa", &mut out);
    masking.cut_off();
    masking.push(b"aa", &mut out);
    masking.finish(&mut out);
    assert_eq!(out, b"******");
}

/// M1.
#[test]
fn empty_and_repeated_values_and_the_longest() {
    assert_eq!(Mask::default().longest(), 0);
    assert_eq!(Mask::new([""]).longest(), 0);
    assert_eq!(Mask::new(Vec::<String>::new()).longest(), 0);
    assert_eq!(Mask::new(["é€", "tok-121-not-real", "ab"]).longest(), 16);

    let mut masking = Mask::new(["", ""]).stream();
    let mut out = Vec::new();
    masking.push(b"any bytes", &mut out);
    assert_eq!(out, b"any bytes");
    assert_eq!(masking.held(), 0);

    assert_eq!(
        masked(&[b"abc", b"", b"abc"], &[b"abc b ab"]),
        b"*** b ab".to_vec()
    );
}

/// M9: the prepared values stay within 64 bytes for each byte of a value and a constant of
/// 4 096 bytes, counted from the tables.
#[test]
fn the_prepared_values_stay_within_their_bound() {
    let long = "a".repeat(4_096);
    let mask = Mask::new([long.as_str()]);
    assert!(
        mask.table_bytes() <= 64 * 4_096 + 4_096,
        "{}",
        mask.table_bytes()
    );

    let key: String = (0..32_768)
        .map(|at| char::from(b'a' + u8::try_from(at % 23).unwrap()))
        .collect();
    let mask = Mask::new([key.as_str()]);
    assert!(
        mask.table_bytes() <= 64 * 32_768 + 4_096,
        "{}",
        mask.table_bytes()
    );

    let many: Vec<String> = (0..1_000)
        .map(|number| format!("value-{number:04}-not-real"))
        .collect();
    let total: usize = many.iter().map(String::len).sum();
    let mask = Mask::new(&many);
    assert!(
        mask.table_bytes() <= 64 * total + 4_096,
        "{}",
        mask.table_bytes()
    );
    assert!(std::mem::size_of_val(&mask) <= 64);
}

/// M9: a match does not walk over the bytes it covers. A stream of one repeated byte
/// under a value of 4 096 such bytes is masked as one run, and no more than the value is
/// held.
#[test]
fn a_long_value_of_one_repeated_byte() {
    let long = "a".repeat(4_096);
    let mask = Mask::new([long.as_str()]);
    let mut masking = mask.stream();
    let mut out = Vec::new();
    let piece = vec![b'a'; 1_000];
    for _ in 0..200 {
        masking.push(&piece, &mut out);
        assert!(masking.held() <= 4_096);
    }
    assert_eq!(masking.held(), 4_096);
    masking.finish(&mut out);
    assert_eq!(out, b"***");
}

/// I3.
#[test]
fn debug_shows_no_value_and_no_byte() {
    let mask = Mask::new(["tok-121-not-real"]);
    let mut masking = mask.stream();
    masking.push(b"abc tok-121-", &mut Vec::new());
    for text in [
        format!("{mask:?}"),
        format!("{mask:#?}"),
        format!("{masking:?}"),
        format!("{masking:#?}"),
    ] {
        assert!(!text.contains("tok-121"), "{text}");
        assert!(!text.contains("not-real"), "{text}");
        assert!(!text.contains("abc"), "{text}");
    }
}
