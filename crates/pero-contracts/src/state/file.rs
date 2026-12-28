//! The pair of functions that turns a document into the bytes of its file and back.

use std::fmt;

use serde::de::{self, DeserializeOwned, DeserializeSeed, Deserializer, IgnoredAny, MapAccess};
use serde::de::{Deserialize, Visitor};
use serde::ser::Serialize;

use crate::format::{FormatVersion, FormatVersionError};

/// One kind of state file: a JSON document with its format version in the member `format`.
pub trait StateFile: Serialize + DeserializeOwned {
    /// What the file is called in messages, for example `run state`.
    const KIND: &'static str;

    /// The newest format version of this kind of file: the one this build writes.
    /// This build reads it and every older one.
    const FORMAT: FormatVersion;

    /// The format version this value carries: its field `format`.
    fn format_version(&self) -> FormatVersion;

    /// The bytes of the file that holds this value.
    ///
    /// The text is indented JSON with one member per line, the members in the order of
    /// declaration, maps sorted by key, and one line feed at the end. Equal values give
    /// equal bytes. A value that does not carry [`Self::FORMAT`] is refused.
    fn to_json(&self) -> Result<Vec<u8>, WriteError> {
        let found = self.format_version();
        if found != Self::FORMAT {
            return Err(WriteError::WrongFormat {
                kind: Self::KIND,
                found: found.get(),
                expected: Self::FORMAT.get(),
            });
        }
        let mut bytes = Vec::new();
        let mut serializer = serde_json::Serializer::pretty(&mut bytes);
        self.serialize(&mut serializer)
            .map_err(|source| WriteError::Json {
                kind: Self::KIND,
                source,
            })?;
        bytes.push(b'\n');
        Ok(bytes)
    }

    /// The value that the bytes of a file hold.
    ///
    /// The bytes must be one JSON object with a format version in the member `format`,
    /// or the result is [`ReadError::Invalid`]. That version is compared with
    /// [`Self::FORMAT`] before the content is read. So a file of a newer Pero gives
    /// [`ReadError::Unsupported`] whatever its other members hold, as long as the whole
    /// file is JSON, and not an error about an unknown member.
    fn from_json(bytes: &[u8]) -> Result<Self, ReadError> {
        let invalid = |source| ReadError::Invalid {
            kind: Self::KIND,
            source,
        };

        // Step 1: the bytes are one JSON object with a format version, and nothing but
        // white space follows it. A failure here comes before the comparison of the
        // versions, also when a newer version was already read.
        let mut deserializer = serde_json::Deserializer::from_slice(bytes);
        let found = FormatProbe
            .deserialize(&mut deserializer)
            .map_err(invalid)?;
        deserializer.end().map_err(invalid)?;
        let Some(version) = found else {
            return Err(invalid(de::Error::missing_field("format")));
        };

        // Step 2: a newer format is reported whatever the other members hold.
        version
            .check_supported(Self::FORMAT)
            .map_err(|source| ReadError::Unsupported {
                kind: Self::KIND,
                source,
            })?;

        // Step 3: the strict read.
        serde_json::from_slice(bytes).map_err(invalid)
    }
}

/// Reads the member `format` of a JSON object and skips every other member without
/// building it, to the end of the object. Anything but an object is an error.
///
/// When the member occurs twice, the first one counts.
struct FormatProbe;

impl<'de> DeserializeSeed<'de> for FormatProbe {
    type Value = Option<FormatVersion>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for FormatProbe {
    type Value = Option<FormatVersion>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON object with the member format")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut found = None;
        while let Some(MemberName { is_format }) = map.next_key()? {
            if is_format {
                let version: FormatVersion = map.next_value()?;
                found.get_or_insert(version);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(found)
    }
}

/// The name of a member, reduced to whether it is `format`.
struct MemberName {
    is_format: bool,
}

impl<'de> Deserialize<'de> for MemberName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<MemberName, D::Error> {
        struct NameVisitor;

        impl Visitor<'_> for NameVisitor {
            type Value = MemberName;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("the name of a member")
            }

            fn visit_str<E: de::Error>(self, name: &str) -> Result<MemberName, E> {
                Ok(MemberName {
                    is_format: name == "format",
                })
            }
        }

        deserializer.deserialize_str(NameVisitor)
    }
}

/// Why the bytes of a state file were not read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    /// The file has a format version newer than this build reads.
    #[error("the {kind} has a format that this version of Pero does not read")]
    Unsupported {
        /// The kind of state file.
        kind: &'static str,
        /// The version that was found and the newest one this build reads.
        #[source]
        source: FormatVersionError,
    },
    /// The bytes are not a document of this kind.
    #[error("the {kind} is not valid")]
    Invalid {
        /// The kind of state file.
        kind: &'static str,
        /// What is wrong, and where.
        #[source]
        source: serde_json::Error,
    },
}

/// Why a value was not written as a state file.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// The value does not carry the format version that this build writes.
    #[error("the {kind} has format version {found}, and this version of Pero writes {expected}")]
    WrongFormat {
        /// The kind of state file.
        kind: &'static str,
        /// The version the value carries.
        found: u32,
        /// The version this build writes.
        expected: u32,
    },
    /// The value could not be written as JSON.
    #[error("the {kind} cannot be written as JSON")]
    Json {
        /// The kind of state file.
        kind: &'static str,
        /// The error of the JSON writer.
        #[source]
        source: serde_json::Error,
    },
}

/// Implements [`StateFile`] for a document with the field `format`.
macro_rules! state_file {
    ($name:ty, $kind:literal) => {
        impl $crate::state::StateFile for $name {
            const KIND: &'static str = $kind;
            const FORMAT: $crate::FormatVersion = $crate::FormatVersion::V1;

            fn format_version(&self) -> $crate::FormatVersion {
                self.format
            }
        }
    };
}

pub(crate) use state_file;

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::state::ActiveRunMarker;

    const MARKER: &str = "{\n  \"format\": 1,\n  \"space\": \"team\",\n  \"workflow\": \"portal-export\",\n  \"run_id\": \"2026-12-10T03-00-02Z_k7f2\"\n}\n";

    fn marker() -> ActiveRunMarker {
        ActiveRunMarker {
            format: ActiveRunMarker::FORMAT,
            space: "team".parse().unwrap(),
            workflow: "portal-export".parse().unwrap(),
            run_id: "2026-12-10T03-00-02Z_k7f2".parse().unwrap(),
        }
    }

    fn unsupported(bytes: &[u8]) -> FormatVersionError {
        match ActiveRunMarker::from_json(bytes) {
            Err(ReadError::Unsupported { kind, source }) => {
                assert_eq!(kind, "active run marker");
                source
            }
            other => panic!("expected Unsupported, got {other:?}"),
        }
    }

    fn invalid(bytes: &[u8]) -> serde_json::Error {
        match ActiveRunMarker::from_json(bytes) {
            Err(ReadError::Invalid { kind, source }) => {
                assert_eq!(kind, "active run marker");
                source
            }
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn writes_the_layout_and_reads_it_back() {
        let bytes = marker().to_json().unwrap();
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), MARKER);
        assert_eq!(ActiveRunMarker::from_json(&bytes).unwrap(), marker());
    }

    #[test]
    fn refuses_to_write_another_format_version() {
        let value = ActiveRunMarker {
            format: FormatVersion::new(2).unwrap(),
            ..marker()
        };
        let error = value.to_json().unwrap_err();
        assert!(matches!(
            error,
            WriteError::WrongFormat {
                kind: "active run marker",
                found: 2,
                expected: 1
            }
        ));
        assert_eq!(
            error.to_string(),
            "the active run marker has format version 2, and this version of Pero writes 1"
        );
        assert!(error.source().is_none());
    }

    #[test]
    fn a_newer_format_wins_over_the_rest_of_the_document() {
        let newer = FormatVersionError::Unsupported {
            found: 2,
            newest: 1,
        };
        assert_eq!(unsupported(br#"{"format":2}"#), newer);
        assert_eq!(unsupported(br#"{"x":[1,{"y":null}],"format":2}"#), newer);
        assert_eq!(unsupported(&MARKER.replace('1', "2").into_bytes()), newer);

        let deep = format!(
            r#"{{"format":2,"x":{}{}}}"#,
            "[".repeat(100_000),
            "]".repeat(100_000)
        );
        assert_eq!(unsupported(deep.as_bytes()), newer);

        let error = ActiveRunMarker::from_json(br#"{"format":2}"#).unwrap_err();
        assert_eq!(
            error.to_string(),
            "the active run marker has a format that this version of Pero does not read"
        );
        assert_eq!(error.source().unwrap().to_string(), newer.to_string());
    }

    #[test]
    fn a_newer_format_does_not_hide_bytes_that_are_not_one_json_document() {
        let inputs: [&[u8]; 9] = [
            br#"{"format":2} x"#,
            br#"{"format":2}{"format":1}"#,
            br#"{"format":2}]"#,
            br#"{"format":2"#,
            br#"{"format":2,"#,
            br#"{"format":2,"space":"te"#,
            br#"{"format":2,"x":nope}"#,
            br#"{"format":2,"x":[1,2}"#,
            br#"{"x":nope,"format":2}"#,
        ];
        for input in inputs {
            invalid(input);
        }
        // The same failures with a readable format, and with the newest number there is.
        invalid(br#"{"format":1} x"#);
        invalid(br#"{"format":1,"x":nope}"#);
        invalid(br#"{"format":4294967295,"x":nope}"#);
        invalid(format!("\u{feff}{}", r#"{"format":2}"#).as_bytes());

        // White space around a whole document is no failure.
        let newer = FormatVersionError::Unsupported {
            found: 2,
            newest: 1,
        };
        assert_eq!(unsupported(b" \n{\"format\":2,\"x\":{}}\t\n "), newer);
    }

    #[test]
    fn bytes_without_a_format_version_are_invalid() {
        let inputs: [&[u8]; 16] = [
            b"",
            b"{",
            b"[]",
            b"[2]",
            b"\"x\"",
            b"5",
            b"true",
            b"null",
            b"{}",
            br#"{"space":"team"}"#,
            br#"{"format":0}"#,
            br#"{"format":-1}"#,
            br#"{"format":4294967296}"#,
            br#"{"format":1.0}"#,
            br#"{"format":"1"}"#,
            br#"{"format":null}"#,
        ];
        for input in inputs {
            invalid(input);
        }
        invalid(&[0xFF, 0xFE, 0x00]);
        invalid(format!("\u{feff}{MARKER}").as_bytes());
        invalid(format!("{MARKER} x").as_bytes());

        let missing = invalid(b"{}");
        assert!(missing.to_string().contains("missing field `format`"));
        let error = ActiveRunMarker::from_json(b"{}").unwrap_err();
        assert_eq!(error.to_string(), "the active run marker is not valid");
        assert!(error.source().is_some());
    }

    #[test]
    fn a_readable_format_leads_to_the_strict_read() {
        invalid(br#"{"format":1,"x":1}"#);
        invalid(br#"{"format":1,"space":"team","workflow":"portal-export"}"#);
        let reordered = br#" {"run_id":"2026-12-10T03-00-02Z_k7f2","workflow":"portal-export","space":"team","format":1} "#;
        assert_eq!(ActiveRunMarker::from_json(reordered).unwrap(), marker());
    }
}
