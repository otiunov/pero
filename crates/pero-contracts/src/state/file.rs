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
    /// The format version is read first and compared with [`Self::FORMAT`]; only then is the
    /// content read. So a file of a newer Pero gives [`ReadError::Unsupported`] whatever
    /// else it holds, and not an error about an unknown member.
    fn from_json(bytes: &[u8]) -> Result<Self, ReadError> {
        let invalid = |source| ReadError::Invalid {
            kind: Self::KIND,
            source,
        };

        let mut found = None;
        let mut deserializer = serde_json::Deserializer::from_slice(bytes);
        let mut probed = FormatProbe(&mut found).deserialize(&mut deserializer);
        if probed.is_ok() {
            probed = deserializer.end();
        }

        // A newer format is reported as soon as the member is found: the rest of such a
        // document may hold anything, so an error behind the member does not count.
        if let Some(version) = found
            && let Err(source) = version.check_supported(Self::FORMAT)
        {
            return Err(ReadError::Unsupported {
                kind: Self::KIND,
                source,
            });
        }
        probed.map_err(invalid)?;
        if found.is_none() {
            return Err(invalid(de::Error::missing_field("format")));
        }

        serde_json::from_slice(bytes).map_err(invalid)
    }
}

/// Reads the member `format` of a JSON object into its slot and skips every other member
/// without building it. Anything but an object is an error.
///
/// The slot is filled as soon as the member is read, so it keeps the version also when a
/// later member fails to parse. When the member occurs twice, the first one counts.
struct FormatProbe<'a>(&'a mut Option<FormatVersion>);

impl<'de> DeserializeSeed<'de> for FormatProbe<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for FormatProbe<'_> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON object with the member format")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(MemberName { is_format }) = map.next_key()? {
            if is_format {
                let version: FormatVersion = map.next_value()?;
                self.0.get_or_insert(version);
            } else {
                map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(())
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
