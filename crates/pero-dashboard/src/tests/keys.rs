//! Unit tests of the keys: the cases 69 and 71, and K1 and K2 next to the code.

use crate::keys::{Entered, KEY_CHARS, Keys, Link, key_matches};

use super::entropy;

/// K1, K2: the keys are the digits of the two halves of the entropy, and `Debug` shows none.
#[test]
fn the_keys_are_the_hexadecimal_digits_of_the_two_halves_of_the_entropy() {
    let mut bytes = [0_u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = index as u8;
    }
    let keys = Keys::from_entropy(bytes);
    assert_eq!(keys.link(), "000102030405060708090a0b0c0d0e0f");
    assert_eq!(keys.session(), "101112131415161718191a1b1c1d1e1f");
    assert_eq!(keys.link().len(), KEY_CHARS);
    assert_eq!(keys.session().len(), KEY_CHARS);

    let keys = Keys::from_entropy([0xAB; 32]);
    assert_eq!(keys.link(), "ab".repeat(16));
    let shown = format!("{keys:?}");
    assert_eq!(shown, "Keys(..)");
    assert!(!shown.contains(keys.link()) && !shown.contains(keys.session()));
}

/// Case 69 (K3): a key equals itself and nothing else.
#[test]
fn case_69_a_key_matches_only_its_own_bytes() {
    let keys = Keys::from_entropy(entropy(69));
    let key = keys.session();
    assert!(key.bytes().any(|byte| byte.is_ascii_lowercase()));

    assert!(key_matches(key, key.as_bytes()));

    // One byte differs, at each of the 32 positions.
    for position in 0..KEY_CHARS {
        let mut other = key.as_bytes().to_vec();
        other[position] = if other[position] == b'0' { b'1' } else { b'0' };
        assert!(!key_matches(key, &other), "position {position}");
        // A difference in one bit only.
        let mut other = key.as_bytes().to_vec();
        other[position] ^= 0x01;
        assert!(!key_matches(key, &other), "position {position}, one bit");
    }

    assert!(!key_matches(key, &key.as_bytes()[..KEY_CHARS - 1]));
    assert!(!key_matches(key, &key.as_bytes()[1..]));
    assert!(!key_matches(key, format!("{key}0").as_bytes()));
    assert!(!key_matches(key, format!("{key}{key}").as_bytes()));
    assert!(!key_matches(key, key.to_ascii_uppercase().as_bytes()));
    assert!(!key_matches(key, b""));
    // The other key of the same entropy.
    assert!(!key_matches(key, keys.link().as_bytes()));
}

/// Case 71 (G5, 5.3): once the key is spent, every entry is refused, and only the first of
/// them asks for the record.
#[test]
fn case_71_a_spent_link_is_refused_and_only_the_first_refusal_asks_for_the_record() {
    let link = Link::new(49_271);

    // Before the key is spent no entry asks for the record, and another method spends
    // nothing.
    assert_eq!(link.enter(false), Entered::Method);
    assert_eq!(link.enter(false), Entered::Method);
    assert_eq!(link.enter(true), Entered::Redirect);

    let record = "the link of the dashboard on 127.0.0.1:49271 was asked for again after it was opened, and refused; if you opened it only once and your browser was refused, someone else has the dashboard: stop this command";
    assert_eq!(
        link.enter(true),
        Entered::Refused {
            warn: Some(record.to_owned())
        }
    );
    assert_eq!(link.enter(false), Entered::Refused { warn: None });
    assert_eq!(link.enter(true), Entered::Refused { warn: None });
}

/// G5: a link whose first refusal was of another method asks for the record once all the
/// same.
#[test]
fn the_record_of_a_spent_link_is_asked_for_once_whatever_the_method() {
    let link = Link::new(1);
    assert_eq!(link.enter(true), Entered::Redirect);
    assert!(matches!(
        link.enter(false),
        Entered::Refused { warn: Some(_) }
    ));
    assert_eq!(link.enter(true), Entered::Refused { warn: None });
}
