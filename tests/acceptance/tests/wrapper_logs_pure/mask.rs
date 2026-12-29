//! Cases 1 to 13, 130 and 131: the mask (specification, M1 to M10, I3, section 4.2).
//!
//! A value is the bytes of its string, and a stream is bytes: the cuts of the divided streams
//! fall inside characters too.

use pero_wrapper::{MASK_TEXT, Mask, MaskStream};

use crate::support::{
    STARS, Xorshift, assert_bytes, masked, masked_byte_by_byte, ref_cut_off, ref_flags, ref_held,
    ref_mask, replace_runs, shown,
};

/// The table of M3: the values, the stream and the masked stream of every row.
const M3: &[(&[&str], &str, &str)] = &[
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

/// The second input of cases 3 and 4: the values, the stream and the masked stream.
const SECOND: (&[&str], &str, &str) = (
    &["s3cr3t-not-real"],
    "pw=s3cr3t-not-real; s3cr3t-not-real s3cr3t-not-re",
    "pw=***; *** s3cr3t-not-re",
);

/// The inputs of cases 3 and 4: every row of M3, and `SECOND`.
fn rows_and_second() -> Vec<(&'static [&'static str], &'static str, &'static str)> {
    M3.iter().copied().chain([SECOND]).collect()
}

/// `out` and `held()` after a call, as the cases write them.
#[track_caller]
fn look(stream: &MaskStream, out: &[u8], expected_out: &str, expected_held: usize) {
    assert_bytes(out, expected_out.as_bytes());
    assert_eq!(stream.held(), expected_held, "held() with {}", shown(out));
}

#[test]
fn case_001_a_value_in_one_piece_is_replaced() {
    let out = masked(&["s3cr3t-not-real"], &[b"pw=s3cr3t-not-real;"]);

    assert_bytes(&out, b"pw=***;");
}

#[test]
fn case_002_the_table_of_m3() {
    assert_eq!(MASK_TEXT, "***");
    assert_eq!(MASK_TEXT.as_bytes(), STARS);

    for (values, stream, expected) in M3 {
        let out = masked(values, &[stream.as_bytes()]);

        assert_bytes(&out, expected.as_bytes());
        assert_bytes(&out, &ref_mask(values, stream.as_bytes()));
    }
}

#[test]
fn case_003_a_stream_divided_at_any_position_gives_the_same() {
    for (values, stream, expected) in rows_and_second() {
        let stream = stream.as_bytes();
        let undivided = masked(values, &[stream]);
        assert_bytes(&undivided, expected.as_bytes());

        for i in 0..=stream.len() {
            let out = masked(values, &[&stream[..i], &stream[i..]]);
            assert!(
                out == undivided,
                "{values:?}, {} divided at {i}: {}, expected {}",
                shown(stream),
                shown(&out),
                shown(&undivided)
            );
        }
    }
}

#[test]
fn case_004_a_stream_pushed_byte_by_byte_gives_the_same() {
    for (values, stream, expected) in rows_and_second() {
        let out = masked_byte_by_byte(values, stream.as_bytes());

        assert!(
            out == expected.as_bytes(),
            "{values:?}, {stream:?} byte by byte: {}, expected {expected:?}",
            shown(&out)
        );
    }
}

#[test]
fn case_005_what_is_held_back_and_when_it_is_settled() {
    let mut s = Mask::new(["secret"]).stream();
    let mut out = Vec::new();

    s.push(b"xxse", &mut out);
    look(&s, &out, "xx", 2);
    s.push(b"c", &mut out);
    look(&s, &out, "xx", 3);
    s.push(b"Q", &mut out);
    look(&s, &out, "xxsecQ", 0);
    s.push(b"secret", &mut out);
    look(&s, &out, "xxsecQ", 6);
    s.push(b"s", &mut out);
    look(&s, &out, "xxsecQ***", 1);
    s.finish(&mut out);
    look(&s, &out, "xxsecQ***s", 0);
}

#[test]
fn case_006_the_replacement_comes_when_the_first_byte_of_its_run_is_settled() {
    let mut s = Mask::new(["ab", "bcd"]).stream();
    let mut out = Vec::new();

    s.push(b"ab", &mut out);
    look(&s, &out, "", 2);
    // The run is not known to have ended: `bc` may still become `bcd`.
    s.push(b"c", &mut out);
    look(&s, &out, "***", 2);
    s.push(b"x", &mut out);
    look(&s, &out, "***cx", 0);
    s.finish(&mut out);
    look(&s, &out, "***cx", 0);
}

#[test]
fn case_007_finish_lets_the_held_bytes_go_and_begins_a_new_stream() {
    let mut s = Mask::new(["s3cr3t-not-real"]).stream();
    let mut out = Vec::new();

    // (a)
    s.push(b"end s3cr3t-not-re", &mut out);
    look(&s, &out, "end ", 13);
    s.finish(&mut out);
    look(&s, &out, "end s3cr3t-not-re", 0);

    // (b) The occurrence does not span the `finish`.
    s.push(b"al", &mut out);
    s.finish(&mut out);
    look(&s, &out, "end s3cr3t-not-real", 0);
}

#[test]
fn case_008_empty_values_repeated_values_and_the_order_of_the_values() {
    // (a), (b)
    let without_values = [Mask::default(), Mask::new([""])];
    for mask in &without_values {
        assert_eq!(mask.longest(), 0);
        let mut s = mask.stream();
        let mut out = Vec::new();
        s.push(b"any bytes", &mut out);
        look(&s, &out, "any bytes", 0);
    }

    // (c)
    let values = ["abc", "", "abc"];
    assert_bytes(&masked(&values, &[b"abc b ab"]), b"*** b ab");
    assert_eq!(Mask::new(values).longest(), 3);

    // (d)
    assert_bytes(&masked(&["abc", "b"], &[b"abc b ab"]), b"*** *** a***");
    assert_bytes(&masked(&["b", "abc"], &[b"abc b ab"]), b"*** *** a***");
}

#[test]
fn case_009_longest_is_the_length_in_bytes() {
    let mask = Mask::new(["é€", "tok-121-not-real", "ab"]);

    assert_eq!("é€".len(), 5);
    assert_eq!(mask.longest(), 16);
}

/// The three alphabets of a round of cases 10 and 131.
const ALPHABETS: [&[&str]; 3] = [
    &["a", "b"],
    &["a", "b", "c", "\n"],
    &["a", "é", "€", "*", "b"],
];

/// One round of cases 10 and 131: one of the alphabets; 1 to 4 values of 1 to 5 letters; a
/// stream of 0 to 23 letters. The draws are in this order.
fn round(rng: &mut Xorshift) -> (Vec<String>, Vec<u8>) {
    let alphabet = ALPHABETS[rng.below(ALPHABETS.len())];

    let mut values = Vec::new();
    for _ in 0..rng.between(1, 4) {
        let len = rng.between(1, 5);
        values.push(letters(rng, alphabet, len));
    }
    let len = rng.between(0, 23);
    let stream = letters(rng, alphabet, len).into_bytes();
    (values, stream)
}

/// This many letters of the alphabet, one draw for each.
fn letters(rng: &mut Xorshift, alphabet: &[&str], count: usize) -> String {
    (0..count)
        .map(|_| alphabet[rng.below(alphabet.len())])
        .collect()
}

#[test]
fn case_010_generated_streams_equal_the_definition_however_they_are_divided() {
    let mut rng = Xorshift::new(0x9E37_79B9_7F4A_7C15);

    for round_number in 0..20_000 {
        let (values, stream) = round(&mut rng);
        let expected = ref_mask(&values, &stream);
        let mask = Mask::new(&values);
        let what = format!("round {round_number}: {values:?}, {}", shown(&stream));

        // Divided at every position.
        for i in 0..=stream.len() {
            let out = pushed_with_looks(&mask, &values, &stream, &[i, stream.len() - i], &what);
            assert!(out == expected, "{what} divided at {i}: {}", shown(&out));
        }

        // In pieces of 1 to 7 random bytes.
        let mut sizes = Vec::new();
        let mut left = stream.len();
        while left > 0 {
            let size = rng.between(1, 7).min(left);
            sizes.push(size);
            left -= size;
        }
        let out = pushed_with_looks(&mask, &values, &stream, &sizes, &what);
        assert!(
            out == expected,
            "{what} in pieces of {sizes:?}: {}",
            shown(&out)
        );
    }
}

/// Pushes `stream` in pieces of these sizes into a new stream of the mask, looks at `held()`
/// after every push, finishes, and returns what was appended.
fn pushed_with_looks(
    mask: &Mask,
    values: &[String],
    stream: &[u8],
    sizes: &[usize],
    what: &str,
) -> Vec<u8> {
    let longest = mask.longest();
    let mut s = mask.stream();
    let mut out = Vec::new();
    let mut pushed = 0;
    for size in sizes {
        s.push(&stream[pushed..pushed + size], &mut out);
        pushed += size;

        let held = s.held();
        assert!(
            held <= longest,
            "{what}: held() is {held}, longest() is {longest}"
        );
        assert_eq!(
            held,
            ref_held(values, &stream[..pushed]),
            "{what}: held() after {pushed} bytes"
        );
    }
    assert_eq!(pushed, stream.len());
    s.finish(&mut out);
    out
}

#[test]
fn case_011_values_of_wide_characters_that_overlap_are_one_run_of_valid_text() {
    let values = ["é€", "€a"];
    let stream = "xé€a€ay";

    // (a) The two values overlap in `é€a`, and `€a` follows directly: all is one run.
    assert_bytes(&masked(&values, &[stream.as_bytes()]), b"x***y");

    // (b) One push per character.
    let mut s = Mask::new(values).stream();
    let mut out = Vec::new();
    let mut character = [0; 4];
    for c in stream.chars() {
        s.push(c.encode_utf8(&mut character).as_bytes(), &mut out);
        assert!(std::str::from_utf8(&out).is_ok(), "after {c:?}: {out:?}");
    }
    s.finish(&mut out);
    assert!(std::str::from_utf8(&out).is_ok(), "{out:?}");
    assert_bytes(&out, b"x***y");
}

#[test]
fn case_012_a_thousand_values_and_one_long_value() {
    // (a)
    let values: Vec<String> = (0..1000)
        .map(|n| format!("value-{n:04}-not-real"))
        .collect();
    assert_eq!(values[0], "value-0000-not-real");
    assert_eq!(values[999], "value-0999-not-real");
    let stream = b"[value-0007-not-real] [value-0999-not-real] [value-1000-not-real]";
    let expected = b"[***] [***] [value-1000-not-real]";

    assert_bytes(&masked(&values, &[stream]), expected);
    assert_bytes(&masked_byte_by_byte(&values, stream), expected);

    // (b)
    let value = "a".repeat(4096);
    let stream = vec![b'a'; 100_000];
    let mut s = Mask::new([&value]).stream();
    let mut out = Vec::new();
    for (index, piece) in stream.chunks(1000).enumerate() {
        s.push(piece, &mut out);
        let expected = (1000 * (index + 1)).min(4096);
        assert_eq!(s.held(), expected, "held() after the push {}", index + 1);
    }
    s.finish(&mut out);
    assert_bytes(&out, b"***");
}

#[test]
fn case_013_debug_of_the_mask_and_of_a_stream_shows_no_value_and_no_byte() {
    let mask = Mask::new(["tok-121-not-real"]);
    let mut s = mask.stream();
    let mut out = Vec::new();
    s.push(b"abc tok-121-", &mut out);

    let texts = [
        format!("{mask:?}"),
        format!("{mask:#?}"),
        format!("{s:?}"),
        format!("{s:#?}"),
    ];
    for text in &texts {
        for secret in ["tok-121", "not-real", "abc"] {
            assert!(!text.contains(secret), "{secret:?} is in {text:?}");
        }
    }
}

#[test]
fn case_130_a_stream_that_is_cut_off_drops_what_was_held() {
    // (a) The held bytes `sec` are dropped, and no occurrence spans the `cut_off`.
    let mut s = Mask::new(["secret"]).stream();
    let mut out = Vec::new();
    s.push(b"xxsec", &mut out);
    look(&s, &out, "xx", 3);
    s.cut_off();
    look(&s, &out, "xx", 0);
    s.push(b"ret!", &mut out);
    look(&s, &out, "xxret!", 0);
    s.finish(&mut out);
    look(&s, &out, "xxret!", 0);

    // (b)
    let mut s = Mask::new(["ab", "bcd"]).stream();
    let mut out = Vec::new();
    s.push(b"ab", &mut out);
    look(&s, &out, "", 2);
    s.push(b"c", &mut out);
    look(&s, &out, "***", 2);
    s.cut_off();
    look(&s, &out, "***", 0);

    // (c) A value that stands whole at the end is dropped with the held bytes and gets no
    // replacement.
    let mut s = Mask::new(["secret"]).stream();
    let mut out = Vec::new();
    s.push(b"a secret", &mut out);
    look(&s, &out, "a ", 6);
    s.cut_off();
    look(&s, &out, "a ", 0);

    // (d)
    let mut s = Mask::new(["aa"]).stream();
    let mut out = Vec::new();
    s.push(b"aaaa", &mut out);
    look(&s, &out, "***", 2);
    s.cut_off();
    look(&s, &out, "***", 0);

    // (e)
    let mut s = Mask::default().stream();
    let mut out = Vec::new();
    s.push(b"abc", &mut out);
    look(&s, &out, "abc", 0);
    s.cut_off();
    look(&s, &out, "abc", 0);

    // (f)
    let mut s = Mask::new(["secret"]).stream();
    let out: Vec<u8> = Vec::new();
    s.cut_off();
    look(&s, &out, "", 0);
}

#[test]
fn case_131_generated_streams_cut_off_at_every_position() {
    let mut rng = Xorshift::new(0x0121_0131_0000_0001);

    for round_number in 0..20_000 {
        let (values, stream) = round(&mut rng);
        let mask = Mask::new(&values);
        let whole_flags = ref_flags(&values, &stream);

        for k in 0..=stream.len() {
            let what = format!(
                "round {round_number}: {values:?}, {} cut off at {k}",
                shown(&stream)
            );
            let mut s = mask.stream();
            let mut out = Vec::new();

            let mut pieces = Vec::new();
            rng.cut(0..k, 7, &mut pieces);
            for piece in pieces {
                s.push(&stream[piece], &mut out);
            }
            let h = s.held();
            assert_eq!(h, ref_held(&values, &stream[..k]), "{what}: held()");

            s.cut_off();
            assert_eq!(s.held(), 0, "{what}: held() after the cut");
            assert!(
                out == ref_cut_off(&values, &stream[..k]),
                "{what}: {}",
                shown(&out)
            );
            // No byte of an occurrence that the writer went on to complete was appended as it
            // is: the flags are those of the whole stream.
            assert!(
                out == replace_runs(&stream[..k - h], &whole_flags[..k - h]),
                "{what}, with the flags of the whole stream: {}",
                shown(&out)
            );

            // The next push begins a new stream.
            let before = out.clone();
            s.push(&stream[k..], &mut out);
            s.finish(&mut out);
            assert!(out.starts_with(&before), "{what}: {}", shown(&out));
            assert!(
                out[before.len()..] == ref_mask(&values, &stream[k..]),
                "{what}: the rest gave {}",
                shown(&out[before.len()..])
            );
        }
    }
}
