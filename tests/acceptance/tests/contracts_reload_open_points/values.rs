//! The texts of the specification, copied byte for byte: `T1`, `T1N`, `T2`, `T3` and `T4` of
//! its section 4.3, and `Ex28` and `Ex29` of its section 6.

/// The file of `T2`.
pub const T2_FILE: &str = "/srv/pero/spaces/team/portal/pero/nightly.yaml";

/// `T1`, an entry without a file.
pub const T1: &str =
    r#"{"space":"team","workflow":"nightly","outcome":"removed","version":2,"findings":[]}"#;

/// `T1N`, the same with `null`.
pub const T1N: &str = r#"{"space":"team","file":null,"workflow":"nightly","outcome":"removed","version":2,"findings":[]}"#;

/// `T2`, an entry with a file.
pub const T2: &str = r#"{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"removed","version":2,"findings":[]}"#;

/// `T3`, the least entry.
pub const T3: &str = r#"{"space":"team","outcome":"accepted","findings":[]}"#;

/// `T4`, the empty text as a file.
pub const T4: &str = r#"{"space":"team","file":"","workflow":"nightly","outcome":"removed","version":2,"findings":[]}"#;

/// `Ex28`, an answer after a change of the management mode, as `to_string_pretty` writes it.
pub const EX28: &str = r#"{
  "files": [
    {
      "space": "archive",
      "file": "/srv/pero/spaces/archive/pero/old-export.yaml",
      "workflow": "old-export",
      "outcome": "removed",
      "version": 4,
      "findings": []
    },
    {
      "space": "sandbox",
      "workflow": "cleanup",
      "outcome": "removed",
      "version": 3,
      "findings": []
    },
    {
      "space": "sandbox",
      "workflow": "export",
      "outcome": "removed",
      "version": 5,
      "findings": []
    },
    {
      "space": "sandbox",
      "file": "/srv/pero/spaces/sandbox/main/pero/nightly.yaml",
      "workflow": "nightly",
      "outcome": "accepted",
      "version": 3,
      "findings": []
    }
  ]
}"#;

/// `Ex28` as `to_string` writes it: the compact text.
pub const EX28_COMPACT: &str = r#"{"files":[{"space":"archive","file":"/srv/pero/spaces/archive/pero/old-export.yaml","workflow":"old-export","outcome":"removed","version":4,"findings":[]},{"space":"sandbox","workflow":"cleanup","outcome":"removed","version":3,"findings":[]},{"space":"sandbox","workflow":"export","outcome":"removed","version":5,"findings":[]},{"space":"sandbox","file":"/srv/pero/spaces/sandbox/main/pero/nightly.yaml","workflow":"nightly","outcome":"accepted","version":3,"findings":[]}]}"#;

/// `Ex29`, a file for whose workflow there is no next version number, as `to_string` writes
/// it.
pub const EX29: &str = r#"{"files":[{"space":"team","file":"/srv/pero/spaces/team/portal/pero/nightly.yaml","workflow":"nightly","outcome":"rejected","version":4294967295,"findings":[{"layer":"environment","message":"the workflow nightly of the space team has the version 4294967295, and there is no next one"}]}]}"#;

/// The message of the one finding of `Ex29`.
pub const EX29_MESSAGE: &str =
    "the workflow nightly of the space team has the version 4294967295, and there is no next one";
