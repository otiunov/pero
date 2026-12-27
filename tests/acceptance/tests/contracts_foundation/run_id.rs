//! Cases 20 to 29: the run id (specification, R1 to R5, G1 to G5).

use std::borrow::Borrow;
use std::collections::BTreeMap;

use pero_contracts::{RunId, RunIdError, Timestamp};
use schemars::JsonSchema;

use crate::support::{json_error, keywords, schema_root, t0, ts};

const EXAMPLE: &str = "2026-12-25T03-00-00Z_k7f2";

#[test]
fn case_20_new_writes_the_start_time_without_colons_and_the_suffix() {
    let text = RunId::new(t0(), 942_734).to_string();

    assert_eq!(text, EXAMPLE);
    assert_eq!(text.len(), 25);
}

#[test]
fn case_21_the_suffix_is_the_entropy_in_base_36() {
    let cases = [
        (0, "0000"),
        (35, "000z"),
        (36, "0010"),
        (942_734, "k7f2"),
        (1_679_615, "zzzz"),
        (1_679_616, "0000"),
        (u32::MAX, "41z3"),
    ];

    for (entropy, suffix) in cases {
        let id = RunId::new(Timestamp::UNIX_EPOCH, entropy);
        assert_eq!(id.suffix(), suffix, "entropy {entropy}");
    }
}

#[test]
fn case_22_new_cuts_the_start_time_to_the_second() {
    let id = RunId::new(ts("2026-12-25T03:00:00.999Z"), 0);

    assert_eq!(id.as_str(), "2026-12-25T03-00-00Z_0000");
    assert_eq!(id.start(), t0());
}

#[test]
fn case_23_new_works_at_both_ends_of_the_range() {
    assert_eq!(
        RunId::new(Timestamp::UNIX_EPOCH, 0).as_str(),
        "1970-01-01T00-00-00Z_0000"
    );
    assert_eq!(
        RunId::new(Timestamp::MAX, 0).as_str(),
        "9998-12-31T23-59-59Z_0000"
    );
}

#[test]
fn case_24_parsing_gives_the_start_the_suffix_and_the_text_back() {
    let id = EXAMPLE.parse::<RunId>().unwrap();

    assert_eq!(id.start(), t0());
    assert_eq!(id.suffix(), "k7f2");
    assert_eq!(id.as_str(), EXAMPLE);
    let as_ref: &str = id.as_ref();
    assert_eq!(as_ref, EXAMPLE);
    let borrowed: &str = id.borrow();
    assert_eq!(borrowed, EXAMPLE);
    assert_eq!(id.to_string(), EXAMPLE);
    assert_eq!(id, RunId::new(t0(), 942_734));
}

#[test]
fn case_25_parsing_rejects_every_other_shape() {
    let inputs = [
        "",
        "2026-12-25T03:00:00Z_k7f2",
        "2026-12-25T03-00-00Z_K7F2",
        "2026-12-25T03-00-00Z_k7f",
        "2026-12-25T03-00-00Z_k7f22",
        "2026-12-25T03-00-00Z-k7f2",
        "2026-12-25T03-00-00_k7f2",
        "2026-12-25t03-00-00z_k7f2",
        " 2026-12-25T03-00-00Z_k7f2",
        "../../../etc/passwd_______",
    ];

    for input in inputs {
        assert_eq!(
            input.parse::<RunId>(),
            Err(RunIdError::Malformed {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_26_parsing_rejects_a_start_time_that_does_not_exist_or_is_out_of_range() {
    let inputs = [
        "2026-02-30T03-00-00Z_k7f2",
        "2026-13-01T03-00-00Z_k7f2",
        "2026-12-25T24-00-00Z_k7f2",
        "2026-12-25T03-00-60Z_k7f2",
        "1969-12-31T23-59-59Z_k7f2",
        "9999-01-01T00-00-00Z_k7f2",
    ];

    for input in inputs {
        assert_eq!(
            input.parse::<RunId>(),
            Err(RunIdError::InvalidTime {
                value: input.to_string()
            })
        );
    }
}

#[test]
fn case_27_run_ids_sort_by_start_time_and_then_by_suffix() {
    let sorted = [
        "2026-12-25T03-00-00Z_zzzz",
        "2026-12-25T03-00-01Z_0000",
        "2026-12-25T03-00-01Z_000a",
    ];
    let id = |text: &str| text.parse::<RunId>().unwrap();

    let mut ids = [id(sorted[2]), id(sorted[0]), id(sorted[1])];
    ids.sort();

    let texts: Vec<&str> = ids.iter().map(RunId::as_str).collect();
    assert_eq!(texts, sorted);
}

#[test]
fn case_28_json_reads_and_writes_one_checked_string_also_as_a_map_key() {
    let id = EXAMPLE.parse::<RunId>().unwrap();

    let json = serde_json::to_string(&id).unwrap();
    assert_eq!(json, format!("\"{EXAMPLE}\""));
    assert_eq!(serde_json::from_str::<RunId>(&json).unwrap(), id);

    let with_colons = "2026-12-25T03:00:00Z_k7f2";
    let message = json_error::<RunId>(&format!("\"{with_colons}\""));
    let expected = RunIdError::Malformed {
        value: with_colons.to_string(),
    }
    .to_string();
    assert!(message.contains(&expected), "{message}");
    assert!(serde_json::from_str::<RunId>("7").is_err());

    let map: BTreeMap<RunId, u8> = serde_json::from_str(&format!("{{\"{EXAMPLE}\":1}}")).unwrap();
    assert_eq!(map.len(), 1);
    assert_eq!(map.get(&id), Some(&1));
    assert_eq!(map.get(EXAMPLE), Some(&1));
    assert_eq!(
        serde_json::to_string(&map).unwrap(),
        format!("{{\"{EXAMPLE}\":1}}")
    );

    let root = schema_root::<RunId>();
    assert_eq!(keywords(&root), ["pattern", "title", "type"]);
    assert_eq!(root["type"], "string");
    assert_eq!(
        root["pattern"],
        "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}-[0-9]{2}-[0-9]{2}Z_[a-z0-9]{4}$"
    );
    assert_eq!(root["title"], "RunId");
    assert!(RunId::inline_schema());
}

#[test]
fn case_29_text_with_characters_of_several_bytes_is_rejected_without_a_panic() {
    // 25 bytes, as long as a run id, but 14 characters.
    let input = format!("{}_k7", "é".repeat(11));
    assert_eq!(input.len(), 25);

    assert_eq!(
        input.parse::<RunId>(),
        Err(RunIdError::Malformed {
            value: input.clone()
        })
    );
}
