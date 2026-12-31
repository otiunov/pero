//! Cases 12 to 15: the examples `Ex28` and `Ex29`, and the frame of an answer (specification,
//! E1 to E4).

use pero_contracts::api::{
    CheckFinding, CheckLayer, DaemonReloadRequest, DaemonReloadResponse, ReloadOutcome,
    ResponseError, STATUS_OK, decode_response, encode_response,
};

use crate::support::{entry, read, removed, replaced, value, wn, written, written_pretty};
use crate::values::{EX28, EX28_COMPACT, EX29, EX29_MESSAGE};

/// The answer of `Ex28`: `DaemonReloadResponse::new` of its four entries, given in the order
/// that the example names.
fn ex28() -> DaemonReloadResponse {
    DaemonReloadResponse::new(vec![
        entry(
            "sandbox",
            Some("/srv/pero/spaces/sandbox/main/pero/nightly.yaml"),
            Some("nightly"),
            ReloadOutcome::Accepted,
            Some(3),
        ),
        removed("sandbox", None, "cleanup", 3),
        removed(
            "archive",
            Some("/srv/pero/spaces/archive/pero/old-export.yaml"),
            "old-export",
            4,
        ),
        removed("sandbox", None, "export", 5),
    ])
}

#[test]
fn case_12_the_answer_after_a_change_of_the_management_mode_is_written_as_shown() {
    let answer = ex28();

    assert_eq!(written_pretty(&answer), EX28);
    assert_eq!(read::<DaemonReloadResponse>(EX28), answer);
    assert_eq!(written(&answer), EX28_COMPACT);

    // The first entry has the space `archive`; the second and the third have no file and the
    // workflows `cleanup` and `export`.
    assert_eq!(answer.files.len(), 4);
    assert_eq!(answer.files[0].space.as_str(), "archive");
    assert_eq!(answer.files[1].file, None);
    assert_eq!(answer.files[1].workflow, Some(wn("cleanup")));
    assert_eq!(answer.files[2].file, None);
    assert_eq!(answer.files[2].workflow, Some(wn("export")));
}

#[test]
fn case_13_the_answer_passes_the_frame_of_a_response() {
    let answer = ex28();

    let (status, body) = encode_response::<DaemonReloadRequest>(&Ok(answer.clone()));

    assert_eq!(status, STATUS_OK);
    assert_eq!(status, 200);
    assert_eq!(
        body,
        EX28_COMPACT.as_bytes(),
        "{}",
        String::from_utf8_lossy(&body)
    );

    match decode_response::<DaemonReloadRequest>(STATUS_OK, &body) {
        Ok(decoded) => assert_eq!(decoded, answer),
        Err(error) => panic!("the body was not read as an answer of daemon_reload: {error:?}"),
    }
}

#[test]
fn case_14_a_file_that_is_a_number_is_no_answer() {
    let text = replaced(
        EX28_COMPACT,
        r#""file":"/srv/pero/spaces/sandbox/main/pero/nightly.yaml""#,
        r#""file":7"#,
    );
    // The text changed, and it is still JSON with the four entries.
    assert_ne!(text, EX28_COMPACT);
    assert_eq!(value(&text)["files"][3]["file"], 7);

    match decode_response::<DaemonReloadRequest>(STATUS_OK, text.as_bytes()) {
        Err(ResponseError::Malformed {
            command, status, ..
        }) => {
            assert_eq!(command, "daemon_reload");
            assert_eq!(status, 200);
        }
        other => panic!("expected ResponseError::Malformed, got {other:?}"),
    }
}

#[test]
fn case_15_the_answer_for_a_file_without_a_next_version_number_reads_and_is_written_back() {
    let answer: DaemonReloadResponse = read(EX29);

    assert_eq!(written(&answer), EX29);

    assert_eq!(answer.files.len(), 1);
    assert_eq!(answer.files[0].version, Some(u32::MAX));
    assert_eq!(answer.files[0].version, Some(4_294_967_295));
    assert_eq!(
        answer.files[0].findings,
        [CheckFinding {
            layer: CheckLayer::Environment,
            step: None,
            message: EX29_MESSAGE.to_string(),
        }]
    );
}
