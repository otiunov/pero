//! The format version that workflow YAML and state files carry in the field `format`.

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{self, Deserialize, Deserializer, Visitor};
use serde::ser::{Serialize, Serializer};

/// The version of a file format: a whole number from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormatVersion(u32);

impl FormatVersion {
    /// The first version of every format.
    pub const V1: FormatVersion = FormatVersion(1);

    /// The version with this number. Versions start at 1.
    pub const fn new(number: u32) -> Result<FormatVersion, FormatVersionError> {
        if number == 0 {
            Err(FormatVersionError::Zero)
        } else {
            Ok(FormatVersion(number))
        }
    }

    /// The number of the version.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Checks that this version is not newer than `newest`, the newest one the reader knows.
    pub const fn check_supported(self, newest: FormatVersion) -> Result<(), FormatVersionError> {
        if self.0 <= newest.0 {
            Ok(())
        } else {
            Err(FormatVersionError::Unsupported {
                found: self.0,
                newest: newest.0,
            })
        }
    }
}

impl fmt::Display for FormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Serialize for FormatVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(self.0)
    }
}

struct FormatVersionVisitor;

impl Visitor<'_> for FormatVersionVisitor {
    type Value = FormatVersion;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a format version, a whole number from 1 to 4294967295")
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<FormatVersion, E> {
        let Ok(number) = u32::try_from(number) else {
            return Err(E::invalid_value(de::Unexpected::Unsigned(number), &self));
        };
        FormatVersion::new(number).map_err(E::custom)
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<FormatVersion, E> {
        match u64::try_from(number) {
            Ok(number) => self.visit_u64(number),
            Err(_) => Err(E::invalid_value(de::Unexpected::Signed(number), &self)),
        }
    }
}

impl<'de> Deserialize<'de> for FormatVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<FormatVersion, D::Error> {
        deserializer.deserialize_u32(FormatVersionVisitor)
    }
}

impl JsonSchema for FormatVersion {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("FormatVersion")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("pero_contracts::format::FormatVersion")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "integer",
            "minimum": 1,
            "maximum": u32::MAX,
        })
    }
}

/// Why a format version was not accepted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FormatVersionError {
    /// The number is 0.
    #[error("format version 0 is not valid: versions start at 1")]
    Zero,
    /// The version is newer than the newest one this reader knows.
    #[error("format version {found} is newer than this version of Pero reads (up to {newest})")]
    Unsupported {
        /// The version that was found.
        found: u32,
        /// The newest version the reader knows.
        newest: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_zero_only() {
        assert_eq!(FormatVersion::new(0), Err(FormatVersionError::Zero));
        assert_eq!(FormatVersion::new(1), Ok(FormatVersion::V1));
        assert_eq!(FormatVersion::new(u32::MAX).unwrap().get(), u32::MAX);
        assert_eq!(FormatVersion::V1.get(), 1);
    }

    #[test]
    fn check_supported_compares_with_the_newest() {
        let v2 = FormatVersion::new(2).unwrap();
        assert_eq!(FormatVersion::V1.check_supported(v2), Ok(()));
        assert_eq!(v2.check_supported(v2), Ok(()));
        assert_eq!(
            v2.check_supported(FormatVersion::V1),
            Err(FormatVersionError::Unsupported {
                found: 2,
                newest: 1
            })
        );
    }

    #[test]
    fn orders_by_number_and_prints_decimal() {
        assert!(FormatVersion::V1 < FormatVersion::new(10).unwrap());
        assert_eq!(FormatVersion::new(10).unwrap().to_string(), "10");
    }

    #[test]
    fn json_is_an_integer_from_one() {
        assert_eq!(serde_json::to_string(&FormatVersion::V1).unwrap(), "1");
        assert_eq!(
            serde_json::from_str::<FormatVersion>("4294967295")
                .unwrap()
                .get(),
            u32::MAX
        );
        let zero = serde_json::from_str::<FormatVersion>("0").unwrap_err();
        assert!(
            zero.to_string()
                .contains(&FormatVersionError::Zero.to_string())
        );
        for text in ["-1", "1.0", "4294967296", "\"1\"", "null", "true", "[1]"] {
            assert!(
                serde_json::from_str::<FormatVersion>(text).is_err(),
                "{text}"
            );
        }
    }

    #[test]
    fn yaml_reads_a_plain_scalar() {
        assert_eq!(
            serde_saphyr::from_str::<FormatVersion>("1").unwrap(),
            FormatVersion::V1
        );
        assert!(serde_saphyr::from_str::<FormatVersion>("0").is_err());
    }

    #[test]
    fn the_schema_is_an_integer_from_one() {
        let schema = serde_json::to_value(schemars::schema_for!(FormatVersion)).unwrap();
        assert_eq!(schema["type"], "integer");
        assert_eq!(schema["minimum"], 1);
        assert_eq!(schema["maximum"], u32::MAX);
        assert_eq!(schema["title"], "FormatVersion");
    }
}
