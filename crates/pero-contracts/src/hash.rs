//! The content hash of a file: SHA-256 over its exact bytes.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::time::{deserialize_text, string_schema};

const PREFIX: &str = "sha256:";
const DIGEST_LEN: usize = 32;
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The SHA-256 digest of some bytes, written `sha256:` and 64 lower-case hexadecimal digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentHash([u8; DIGEST_LEN]);

impl ContentHash {
    /// The hash of exactly these bytes.
    pub fn of(bytes: &[u8]) -> ContentHash {
        ContentHash(Sha256::digest(bytes).into())
    }
}

/// The value of a lower-case hexadecimal digit.
fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

impl FromStr for ContentHash {
    type Err = ContentHashError;

    fn from_str(value: &str) -> Result<ContentHash, ContentHashError> {
        let malformed = || ContentHashError::Malformed {
            value: value.to_owned(),
        };
        let digits = value.strip_prefix(PREFIX).ok_or_else(malformed)?.as_bytes();
        let (pairs, rest) = digits.as_chunks::<2>();
        if pairs.len() != DIGEST_LEN || !rest.is_empty() {
            return Err(malformed());
        }
        let mut digest = [0u8; DIGEST_LEN];
        for (byte, [high, low]) in digest.iter_mut().zip(pairs) {
            let high = hex_value(*high).ok_or_else(malformed)?;
            let low = hex_value(*low).ok_or_else(malformed)?;
            *byte = high << 4 | low;
        }
        Ok(ContentHash(digest))
    }
}

impl fmt::Display for ContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::with_capacity(PREFIX.len() + DIGEST_LEN * 2);
        text.push_str(PREFIX);
        for byte in self.0 {
            for nibble in [byte >> 4, byte & 0x0f] {
                if let Some(digit) = HEX_DIGITS.get(usize::from(nibble)) {
                    text.push(char::from(*digit));
                }
            }
        }
        f.write_str(&text)
    }
}

impl Serialize for ContentHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ContentHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<ContentHash, D::Error> {
        deserialize_text(deserializer, "a content hash, such as sha256:ba78…")
    }
}

impl JsonSchema for ContentHash {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("ContentHash")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::hash::ContentHash")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        string_schema("^sha256:[0-9a-f]{64}$")
    }
}

/// Why a text is not a content hash.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContentHashError {
    /// The text does not have the canonical form.
    #[error(
        "content hash {value:?} is malformed: expected sha256: followed by 64 lower-case hexadecimal digits"
    )]
    Malformed {
        /// The whole input.
        value: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABC: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const EMPTY: &str = "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    #[test]
    fn of_is_sha_256() {
        assert_eq!(ContentHash::of(b"abc").to_string(), ABC);
        assert_eq!(ContentHash::of(b"").to_string(), EMPTY);
        assert_eq!(ContentHash::of(b"abc"), ContentHash::of(b"abc"));
        assert_ne!(ContentHash::of(b"abc"), ContentHash::of(b"abc\n"));
    }

    #[test]
    fn parsing_accepts_only_the_canonical_form() {
        assert_eq!(ABC.parse::<ContentHash>().unwrap(), ContentHash::of(b"abc"));
        let upper = ABC.replace("ba78", "BA78");
        let short = &ABC[..ABC.len() - 1];
        let long = format!("{ABC}0");
        let spaced = format!(" {ABC}");
        let other_prefix = ABC.replace("sha256:", "sha512:");
        let no_prefix = &ABC[7..];
        let not_hex = ABC.replace("ba78", "ga78");
        let wide = ABC.replace("ba", "é");
        for text in [
            "",
            "sha256:",
            &upper,
            short,
            &long,
            &spaced,
            &other_prefix,
            no_prefix,
            &not_hex,
            &wide,
        ] {
            assert_eq!(
                text.parse::<ContentHash>(),
                Err(ContentHashError::Malformed {
                    value: text.to_owned()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn json_is_one_checked_string() {
        let hash = ContentHash::of(b"abc");
        let json = serde_json::to_string(&hash).unwrap();
        assert_eq!(json, format!("\"{ABC}\""));
        assert_eq!(serde_json::from_str::<ContentHash>(&json).unwrap(), hash);
        let error = serde_json::from_str::<ContentHash>("\"sha256:12\"").unwrap_err();
        let typed = "sha256:12".parse::<ContentHash>().unwrap_err();
        assert!(error.to_string().contains(&typed.to_string()));
        assert!(serde_json::from_str::<ContentHash>("12").is_err());
    }
}
