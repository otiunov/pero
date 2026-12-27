//! Cases 30 to 33: the content hash (specification, H1 to H3, G1, G2 and G5).

use pero_contracts::{ContentHash, ContentHashError};
use schemars::JsonSchema;

use crate::support::{keywords, schema_root};

const ABC: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const EMPTY: &str = "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

#[test]
fn case_30_of_is_the_sha_256_digest_of_the_bytes() {
    assert_eq!(ContentHash::of(b"abc").to_string(), ABC);
    assert_eq!(ContentHash::of(b"").to_string(), EMPTY);
}

#[test]
fn case_31_equal_bytes_give_equal_hashes() {
    assert_eq!(ContentHash::of(b"abc"), ContentHash::of(b"abc"));
    assert_ne!(ContentHash::of(b"abc"), ContentHash::of(b"abc\n"));
}

#[test]
fn case_32_parsing_accepts_only_the_canonical_form() {
    let h = ContentHash::of(b"abc");
    let text = h.to_string();
    let x = text.strip_prefix("sha256:").unwrap();
    assert_eq!(x.len(), 64);

    assert_eq!(text.parse::<ContentHash>(), Ok(h));

    let inputs = [
        String::new(),
        "sha256:".to_string(),
        x.to_string(),
        format!("SHA256:{x}"),
        format!("md5:{x}"),
        format!("sha256:{}", &x[..63]),
        format!("sha256:{x}0"),
        format!("sha256:B{}", &x[1..]),
        format!("sha256:{}g", &x[..63]),
        format!(" sha256:{x}"),
    ];
    for input in inputs {
        assert_eq!(
            input.parse::<ContentHash>(),
            Err(ContentHashError::Malformed {
                value: input.clone()
            })
        );
    }
}

#[test]
fn case_33_json_writes_and_reads_one_checked_string() {
    let h = ContentHash::of(b"abc");

    let json = serde_json::to_string(&h).unwrap();
    assert_eq!(json, format!("\"{ABC}\""));
    assert_eq!(serde_json::from_str::<ContentHash>(&json).unwrap(), h);

    assert!(serde_json::from_str::<ContentHash>("\"abc\"").is_err());
    assert!(serde_json::from_str::<ContentHash>("1").is_err());

    let root = schema_root::<ContentHash>();
    assert_eq!(keywords(&root), ["pattern", "title", "type"]);
    assert_eq!(root["type"], "string");
    assert_eq!(root["pattern"], "^sha256:[0-9a-f]{64}$");
    assert_eq!(root["title"], "ContentHash");
    assert!(ContentHash::inline_schema());
}
