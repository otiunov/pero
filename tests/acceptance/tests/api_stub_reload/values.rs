//! The texts of the section “Values” of `test-cases.md`, one constant for each, under the name
//! that the test cases use. A script copied them from that file and checked every size and
//! every hash that the test cases state; none was typed by hand.
//!
//! No text names a time zone, so layer 1 reads nothing but the bytes that it is given (156,
//! GE6). The texts that name `nightly` name the variable `NIGHTLY_BUCKET`, and those that name
//! `report` name the secret `REPORT_KEY`: a space that lacks the name gives the file a finding
//! of layer 2, and nothing else in these texts can fail layer 2 when a source root is given.

/// `N2`, 146 bytes, `sha256:a6ec6891330e4e176dd381f2b909eb01ee9b9b1864ae328c2dd63daac6e2d333`. It passes layer 1 and names `nightly`.
pub const N2: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py\n    timeout: 10m\n";

/// `N3`, 182 bytes, `sha256:ff39118601f7b183cac93132c6a66afcee53660145a44fb146348b71341c848c`. It passes layer 1 and names `nightly`. Its step has the working directory `./loader`, which is a finding of layer 2 when no source root is given; so a reload that accepts `N3` has passed a root (RL10).
pub const N3: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export, second draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    workdir: ./loader\n    run: uv run load.py\n    timeout: 10m\n";

/// `N4`, 165 bytes, `sha256:acb414b747b91c464bbf38502c7c2f049ba13ea9f22a23e1d963898febf1618f`. It passes layer 1 and names `nightly`.
pub const N4: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export, third draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py --all\n    timeout: 20m\n";

/// `NP`, 194 bytes, `sha256:653cf3c0dcef28d9b553f8adab7a9dfd33634cb4c7bc5c0b59ba68405d6b675f`. It passes layer 1 and names `nightly`; its step `load` has a probe (case 70).
pub const NP: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export, with a probe\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    run: uv run load.py\n    timeout: 10m\n    probe: uv run load.py --check\n";

/// `R1`, 113 bytes, `sha256:d9b13e2755bf54ef1e44f0e249b43a7106243198e4a1090557d1f4a07c795b07`. It passes layer 1 and names `report`.
pub const R1: &str = "format: 1\nname: report\nsteps:\n  - id: report\n    run: uv run report.py\n    timeout: 5m\n    secrets: [REPORT_KEY]\n";

/// `R2`, 138 bytes, `sha256:baaf24b96db921a8429ff13cdf596991691318d6430014451765802a2bf71a85`. It passes layer 1 and names `report`.
pub const R2: &str = "format: 1\nname: report\ndescription: Wide\nsteps:\n  - id: report\n    run: uv run report.py --wide\n    timeout: 5m\n    secrets: [REPORT_KEY]\n";

/// `E1`, 102 bytes, `sha256:ee69a1de087f590f891e0d0d553ecd7506554b4e34dbaa804a871709662a4b61`. It passes layer 1 and names `report-eu`; it names nothing of a space.
pub const E1: &str = "format: 1\nname: report-eu\nsteps:\n  - id: report\n    run: uv run report.py --region eu\n    timeout: 5m\n";

/// `X`, 183 bytes, `sha256:bc24953d9346cca31b00696bd6a070a0200da1bb3f8a21ce3894dea1811d1366`. It fails layer 1 with one finding: it is `N3` with a fault of the syntax after its `name`.
pub const X: &str = "format: 1\nname: nightly\ndescription: Loads the nightly export, second draft\nvars: [NIGHTLY_BUCKET]\nsteps:\n  - id: load\n    workdir: ./loader\n    run: [uv run load.py\n    timeout: 10m\n";

/// The name of the workflow that `W(n)` names: `w01` to `w25`.
pub fn w_name(n: u32) -> String {
    format!("w{n:02}")
}

/// `W(n)` of the test cases, for `n` from 1 to 25: `W(1)` names `w01` and has 72 bytes,
/// `W(25)` names `w25` and has 73. Each passes layer 1 and names nothing of a space (case 69).
pub fn w(n: u32) -> String {
    format!(
        "format: 1\nname: {}\nsteps:\n  - id: only\n    run: echo {n}\n    timeout: 1m\n",
        w_name(n)
    )
}

/// The workflow that one of the texts above names, as “Values” says: the cases 58 to 60 read
/// it for every file of a folder that agrees with its space one to one.
#[track_caller]
pub fn named_by(text: &str) -> &'static str {
    match text {
        N2 | N3 | N4 | NP => "nightly",
        R1 | R2 => "report",
        E1 => "report-eu",
        _ => panic!("“Values” does not say which workflow this text names: {text:?}"),
    }
}
