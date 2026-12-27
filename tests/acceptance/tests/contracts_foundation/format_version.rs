//! Cases 3 to 9: the format version (specification, F1 to F5 and G5).

use pero_contracts::{FormatVersion, FormatVersionError};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::support::{json_error, keywords, schema_root, yaml_error};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: FormatVersion,
}

fn version(number: u32) -> FormatVersion {
    FormatVersion::new(number).unwrap()
}

#[test]
fn case_03_new_rejects_zero_and_accepts_one_to_the_largest_number() {
    assert_eq!(FormatVersion::new(0), Err(FormatVersionError::Zero));

    assert_eq!(FormatVersion::new(1), Ok(FormatVersion::V1));
    assert_eq!(FormatVersion::V1.get(), 1);

    assert_eq!(
        FormatVersion::new(u32::MAX).map(FormatVersion::get),
        Ok(u32::MAX)
    );
}

#[test]
fn case_04_check_supported_accepts_up_to_the_newest_version() {
    let v1 = FormatVersion::V1;
    let v2 = version(2);

    assert_eq!(v1.check_supported(v1), Ok(()));
    assert_eq!(v1.check_supported(v2), Ok(()));
    assert_eq!(
        v2.check_supported(v1),
        Err(FormatVersionError::Unsupported {
            found: 2,
            newest: 1
        })
    );
}

#[test]
fn case_05_versions_order_by_number_and_print_as_decimal() {
    assert!(version(1) < version(2));

    assert_eq!(FormatVersion::V1.to_string(), "1");
    assert_eq!(version(u32::MAX).to_string(), "4294967295");
}

#[test]
fn case_06_json_writes_and_reads_an_integer() {
    assert_eq!(serde_json::to_string(&FormatVersion::V1).unwrap(), "1");

    assert_eq!(
        serde_json::from_str::<FormatVersion>("1").unwrap(),
        FormatVersion::V1
    );
    assert_eq!(serde_json::from_str::<FormatVersion>("7").unwrap().get(), 7);
}

#[test]
fn case_07_json_rejects_everything_but_an_integer_from_one() {
    for json in ["0", "-1", "1.0", "4294967296", "\"1\"", "null", "true"] {
        assert!(
            serde_json::from_str::<FormatVersion>(json).is_err(),
            "{json} must not be read as a format version"
        );
    }

    let message = json_error::<FormatVersion>("0");
    assert!(
        message.contains("format version 0 is not valid: versions start at 1"),
        "{message}"
    );
}

#[test]
fn case_08_yaml_reads_a_plain_scalar_and_rejects_zero() {
    let document: Document = serde_saphyr::from_str("format: 1\n").unwrap();
    assert_eq!(document.format, FormatVersion::V1);

    let message = yaml_error::<Document>("format: 0\n");
    assert!(
        message.contains("format version 0 is not valid"),
        "{message}"
    );
}

#[test]
fn case_09_the_schema_is_an_integer_from_one() {
    let root = schema_root::<FormatVersion>();

    assert_eq!(keywords(&root), ["maximum", "minimum", "title", "type"]);
    assert_eq!(root["type"], "integer");
    assert_eq!(root["minimum"].as_f64(), Some(1.0));
    assert_eq!(root["maximum"].as_f64(), Some(4_294_967_295.0));
    assert_eq!(root["title"], "FormatVersion");

    assert!(FormatVersion::inline_schema());
}
