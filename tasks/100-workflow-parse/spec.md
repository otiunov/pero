# 100-workflow-parse: reading a workflow file

Design pass 1, iteration 1.

## 1. Scope

The line of the board: part Workflow, crate `pero-workflow`. “YAML parsing into the contract types, format version, unknown fields and later-wave fields rejected with clear errors.” Depends on 020.

In scope:

- The reader of a workflow file: bytes in, a `pero_contracts::workflow::Workflow` or one typed fault out.
- The rules of the text that 011 left to this task (its section 1 and its note for 100): the encoding, the size, the YAML features a workflow file may not use, several documents, duplicate keys, the parser options, how a YAML scalar reaches the contract types.
- The format version: read first, by the reader itself.
- The fault type: its variants, the place of a fault, the wording and the bounds of a message.
- The fault for a field of a later wave.

Out of scope, with the task that owns it:

- Everything that compares two values of a file or says what a workflow needs to run: 101-workflow-validate (the table of section 1.1).
- The cron expression and the time zone: 102-workflow-cron. Here `schedule.cron` and `schedule.timezone` are text.
- Turning a fault into a finding of `pero check`, the report and its layers: 220 (016, B25 to B28).
- Reading files from a folder, which file names which workflow, the name of a file: 131 and 220 (016, B39).
- The contract types. This task reads them and changes none.

### 1.1 Where 100 ends and 101 begins

100 answers one question: is this text a `Workflow` value? 101 answers the next one: can this `Workflow` value run? A fault that is decided by the text, or by one value and the type of its field, is a fault of reading. A fault that needs two values of the file, or a rule about what a workflow must have, is a fault of validation. 101 takes a `&Workflow`; it never reads YAML and never needs the text.

| Fault | Task |
| --- | --- |
| The file is too large, is not UTF-8, is empty, is not YAML, holds a second document | 100 |
| An anchor, an alias, a tag, a merge key | 100 |
| `format` is missing, is not a whole number, is `0`, is newer than this build reads | 100 |
| An unknown field, a field of a later wave, a missing required field, a key written twice | 100 |
| A value of the wrong shape or kind: a list where text is expected, null where a list is expected, `yes` where `true` or `false` is expected | 100 |
| A value that breaks the rule of its own type (011, R7 to R13): a name, a duration, a whole number from 1, one of the allowed words | 100: the contract type decides, the reader reports |
| No step at all; two steps with one id; a `needs` entry that names no step, the step itself, or one step twice; a cycle | 101 |
| An empty or blank `run` or `probe`; a step or a command without a timeout, or with `timeout: 0s` | 101 |
| A `default` that does not match its `type`; `choices` on a parameter that is not a `choice`, or none on one that is; a name twice in `secrets`, `vars` or `choices` | 101 |
| The content hash | 101 |
| The cron expression, the time zone | 102 |
| Secrets, variables, pools, working directories, programs, schema files | 220, layer 2 |

The second half of the table is the list of 011, R14: each of those documents reads (statement G4).

## 2. Decisions

| # | Decision | Follows from |
| --- | --- | --- |
| D1 | Two entry points. `parse_bytes(&[u8])` is the reader of a file. `parse(&str)` stays with its signature and is `parse_bytes` of the bytes of the text | 020, section 10 (“keep the signature”); 016, B23 and A49: the rule on UTF-8 belongs to the reader, so it must see bytes |
| D2 | Reading has five stages in a fixed order: size, encoding, YAML, format, fields and values. A read ends at the first fault | Concept, “Preflight check”, layer 1 (“syntax, unknown fields, …”); 016, B26 (a fixed order); `serde` stops at the first fault |
| D3 | A workflow file has at most 262,144 bytes | Lightness budget (CLAUDE.md, design rules); 011, A23 leaves the bound to this task. 262,144 bytes as a JSON string are at most 524,288, so every file that reads also fits a request of `workflow_check` or `workflow_apply` under `MAX_REQUEST_BYTES` (013). Assumption A1 |
| D4 | A workflow file is UTF-8. A byte order mark of UTF-8 at the start is skipped | 016, B23 and A49. The byte order mark: assumption A9 |
| D5 | The YAML stage reads the file once with the parser that `serde-saphyr` is built on, through the re-export `serde_saphyr::granit_parser`, before `serde` sees it | CLAUDE.md, “Serialization” (YAML is read with `serde-saphyr`) and “Dependencies” (no new crate). Reasons in section 3: the library cannot switch anchors and tags off, it reports a fault of the syntax after the faults of earlier fields, and it reads `format` in the order of the lines |
| D6 | Format 1 has no anchors, no aliases, no merge keys and no tags, and a file holds one document | Design rule “No templates, expressions or functions in YAML”; lightness budget: the measurement of section 3; 011, note for 100. A rule that rejects can be lifted later without breaking a file, the reverse cannot. Assumption A2 |
| D7 | A key written twice in one mapping is a fault | Design rule “Validation rejects unknown fields”: a file says one thing in one place. It is the default of the library |
| D8 | `format` is judged before every other field, by the reader itself, and is written as a plain decimal number | Concept, “Workflow definition”: the format version exists so that a build can say that a file is newer than it. 011, A1, R7 and its note for 100 (“a first look at `format` alone gives the better message”); 010, code review 1, finding 6 (`0x1`, `+1` and `1_0` read as versions). Assumption A4 |
| D9 | The parser options are strict where the library lets a scalar change its kind silently: only `true` and `false` are booleans, a number has no underscores and no leading zero | 011, note for 100: the options are this task’s. `no_schema` stays off, so 011, Y1 holds: a text field takes any scalar as its text. Assumption A5 |
| D10 | Null is what 011 fixed: absent for an optional scalar or block, a fault for a list, a map and a required field | CLAUDE.md, “Contracts”; 011, A8 and R5. The person’s decision on null read as absent (011, design review 1, finding 4) is open; this task does not take it. Section 11 |
| D11 | A field of a later wave has a message of its own that names the feature, only when it stands at its place. The names come from `pero_contracts::workflow::LATER_FIELDS` and nowhere else | CLAUDE.md, “Scope”: “Validation rejects the YAML fields of these features”; 011, D2 and L1 to L4 |
| D12 | The fault is one enum, `ParseError`, with the failing value in its fields. Its `Display` text is the whole finding, one sentence. It has no source: what the cause held, the place, the field and the value, is in the fields | CLAUDE.md, “Errors”; 016, B28: a finding is one sentence. A command prints an error with each of its causes (020, A11), so the error of the library as a source would print the same fault a second time, in the words of the library; the faults of stages 1 to 4 have no error of the library at all; and with typed fields only, a `ParseError` can be compared as a value. Assumption A6 |
| D13 | A fault names its place as a line and a column. It names no path of fields and no step | 016, B28. Assumption A7 |
| D14 | The reader words what it knows. The text of the library is taken only for a fault of the syntax and for a fault the reader has no words for. Every message is one line and bounded | CLAUDE.md, “Errors”; 016, B28. The default text of the library has several lines and hints for a developer (section 3) |
| D15 | A read reports one fault, not all | D2. Assumption A3 |
| D16 | The reader does not know the name of the file and does not compare it with `name` | 011, A22; 016, B39: a file names a workflow by its `name` |
| D17 | The acceptance tests call the crate in process, on byte strings: no daemon, no clock, no folder | CLAUDE.md, “Tests”. The crate is a library and a pure function. Until 220 no command shows a fault of reading, so a test through the daemon would see nothing new (section 8) |

## 3. What the library does by itself, and what the reader adds

Checked with a prototype against `serde-saphyr` 3.2.0 and `granit-parser` 3.1.1, the versions of `Cargo.lock`. “Default” means `serde_saphyr::from_str::<Workflow>` with the default options, which is what the stub of 020 does.

| Feature | The library by default | The reader |
| --- | --- | --- |
| Bytes that are not UTF-8 | `from_slice` fails with `input is not valid UTF-8`. UTF-16 is not decoded | `NotUtf8` with the offset, before the library sees the bytes |
| A large file | No limit on the size. The budget allows 1,000,000 events | `TooLarge` above 262,144 bytes |
| Anchors and aliases | Read and expanded. A file of 1,601 bytes with nine-fold aliases thirty levels deep ends with a budget error after 1,000,000 events: 0.14 s and a peak of 173 MB of memory | `Anchor` at the first anchor of that file, after 25 µs and with a peak of 2.3 MB. `Alias` for `*` at the start of a value |
| Merge keys (`<<`) | Merged | `MergeKey` |
| Tags | `!!binary` is decoded, a custom tag such as `!env` is dropped silently, `on_overlap: !queue` reads as `queue` | `Tag` for every tag |
| Several documents | An error with a hint for a developer (`use from_str_multiple …`) | `SeveralDocuments`, in the YAML stage |
| A key twice | An error with the hint `set DuplicateKeyPolicy in Options if acceptable` | `DuplicateKey` |
| An empty file, a file of comments | `unexpected end of input` | `Empty` |
| A byte order mark | Skipped at the start, not counted in a column. An error inside the file | The same |
| Tabs | An error as indentation. Fine after a colon, inside a value, before a comment | The same, as `Syntax` |
| Control characters | An error wherever they stand, also in a comment and inside quotes | The same, as `Syntax` |
| A key of more than 1,024 characters | An error | The same, as `Syntax` |
| Deep nesting | The parser refuses more than 255 flow collections or 255 block collections inside each other | The same, as `Syntax`. The types are five levels deep, so a file that is nested deeper and passes the parser fails where it leaves the format |
| Directives | `%YAML 1.1`, `%YAML 1.2`, `%TAG` and unknown ones are accepted and change nothing. `%YAML 2.0` is an error | The same |
| `yes`, `no`, `on`, `off`, `y`, `n` | Booleans: `enabled: yes` is true, and a parameter with `default: yes` has the boolean `true` | Not booleans: a fault for `enabled`, the text `yes` for a `default` |
| `1_000` | The number 1000 | Not a number: a fault for `max_runs`, the text `1_000` for a `default` |
| `010` | A fault for `max_runs`. For a `default`, the number 10 with a fraction | A fault for `max_runs`, the text `010` for a `default` |
| `0x10`, `0o17`, `0b11`, `+3` | The numbers 16, 15, 3 and 3. No option switches them off | The same, except for `format` |
| Null | Absent for an `Option`, an error for a `String`, a list and a map | The same (D10) |
| The order of faults | The order of the lines. A `run` that is indented one blank too little is reported as a missing field `run` on the line before | A fault of the syntax first, wherever it stands |
| `format` | Read in the order of the lines, so a file of a later format fails on its first unknown field. `0x1`, `+1` and `0o1` read as version 1 | Read first, in decimal digits only |
| The text of an error | By default several lines with a snippet of the file. Hints for a developer | One sentence |

The measurements for files at the size limit, on the prototype in a release build on macOS, each run with a limit of ten seconds. The memory is the peak resident memory of the whole process. They are evidence for D3 and D6, not a test: a test never depends on how long something takes.

| File of 262,144 bytes | Result | Time | Peak memory |
| --- | --- | --- | --- |
| `[` repeated; `{` repeated; `- ` repeated; `? ` repeated; lines indented one blank more each | `Syntax` at the 256th level | under 0.2 ms | 2.8 MB |
| One key of 262,000 characters; one quote that is not closed | `Syntax` | under 0.3 ms | 2.8 MB |
| One value of 262,000 characters; 131,000 empty comments | reads | 0.5 ms; 2 ms | 3.3 MB |
| A name of 262,000 characters | `InvalidValue` with a message of 303 characters | 3 ms | 3.6 MB |
| 14,562 steps, one on a line; 17,474 steps in one flow list | reads | 36 ms; 43 ms | 9.0 MB; 9.9 MB |
| 7,311 parameters | reads | 23 ms | 7.4 MB |
| `---` on every line; an anchor on every line | `SeveralDocuments`; `Anchor` | under 0.1 ms | 2.6 MB |

A process that reads an empty file has a peak of 2.2 MB, and one that reads HELLO 2.8 MB.

## 4. The crate: files and ownership

The task owns `crates/pero-workflow/`. It replaces the stub of 020 in `src/lib.rs`: the body of `parse`, the variants of `ParseError`, the crate documentation and the unit test of 020, case 67, which asserts the variant and the text of the stub. That test is a unit test inside the crate, not a frozen acceptance test.

How the crate is split into modules is the developer’s choice. A layout that leaves room for 101 and 102: `src/lib.rs` (the documentation and the exports), `src/read.rs` (the stages), `src/error.rs` (`ParseError`, `Place` and the messages). Everything named in section 5 is exported from the root of the crate.

## 5. Interface

```rust
use pero_contracts::workflow::Workflow;

/// The largest workflow file that is read, in bytes.
pub const MAX_WORKFLOW_BYTES: usize = 262_144;

/// The workflow that the bytes of a workflow file hold.
pub fn parse_bytes(bytes: &[u8]) -> Result<Workflow, ParseError>;

/// The workflow that the text of a workflow file holds: `parse_bytes(text.as_bytes())`.
pub fn parse(text: &str) -> Result<Workflow, ParseError>;

/// A place in a workflow file. Both numbers start at 1; a column counts characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    pub line: u32,
    pub column: u32,
}

impl std::fmt::Display for Place { /* `line 4, column 5` */ }

/// Why the bytes are not a workflow.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    /// The file has more than `MAX_WORKFLOW_BYTES` bytes.
    TooLarge { bytes: usize },
    /// The file is not UTF-8. `offset` is the index of the first byte that is not valid.
    NotUtf8 { offset: usize },
    /// The file has no content: no document, or a document without a node.
    Empty,
    /// The file is not YAML. `message` is the description of the parser.
    Syntax { place: Place, message: String },
    /// A second document starts at `place`.
    SeveralDocuments { place: Place },
    /// An anchor (`&name`) stands at `place`.
    Anchor { place: Place },
    /// An alias (`*name`), or a `*` where a value starts, stands at `place`.
    Alias { place: Place },
    /// A tag stands at `place`. `tag` is the tag as written, such as `!!str`.
    Tag { place: Place, tag: String },
    /// A merge key (`<<`) stands at `place`.
    MergeKey { place: Place },
    /// `format` is a whole number that this build does not read: `0`, or more than 1.
    UnsupportedFormat { place: Place, found: u32 },
    /// A field that the mapping does not have. `allowed` holds the fields it has.
    UnknownField { place: Place, field: String, allowed: Vec<&'static str> },
    /// A field of a later wave, at its place. `feature` is what it belongs to.
    LaterField { place: Place, field: &'static str, feature: &'static str },
    /// A required field is missing in the mapping that starts at `place`.
    MissingField { place: Place, field: &'static str },
    /// A key is written a second time, at `place`, in one mapping.
    DuplicateKey { place: Place, key: String },
    /// A value is of the wrong shape or kind, or breaks the rule of its type.
    InvalidValue { place: Place, message: String },
}

impl ParseError {
    /// The place of the fault: `None` for `TooLarge`, `NotUtf8` and `Empty`.
    pub fn place(&self) -> Option<Place>;
}
```

`ParseError` implements `std::error::Error` and `Display` through `thiserror`. No variant has a source. The enum is not `#[non_exhaustive]`. The fields hold the values as the file has them, uncut; only the `Display` text and the two `message` fields are bounded (M3, M4).

## 6. Behaviour

In this section a *file* is a byte string, “reads” means that `parse_bytes` returns `Ok`, and “fails with X” means that it returns `Err` of the variant X. `at(l, c)` is `Place { line: l, column: c }`. The examples of section 7 give the exact values.

### 6.1 General

- G1. `parse_bytes` and `parse` are functions of their argument alone. They read no file, no clock, no environment variable and no global state, and they print nothing. The same bytes give an equal result on every call, on Linux and on macOS.
- G2. `parse(text)` equals `parse_bytes(text.as_bytes())` for every text.
- G3. No byte string makes the reader panic: every one gives `Ok` or `Err`.
- G4. A file that reads gives the value that the contract types of 011 define for it. For every document of the sets VALID (17) and UNCHECKED (24) of the 011 tests, and for its named documents MIN, EXAMPLE, NULLS, SCALARS, LITERAL and FOLDED, the reader gives a value equal to `serde_saphyr::from_str::<Workflow>` of the text. Every document of the sets INVALID (63) and LATER (10) fails. The sets are in `tests/acceptance/tests/contracts_workflow/support.rs`.
- G5. `ParseError` is `Debug`, `Clone`, `PartialEq`, `Eq`, `Send`, `Sync` and `'static`, and `std::error::Error::source` of every value is `None`.

### 6.2 Stages and order

- O1. Reading has five stages, in this order. The fault that is reported is the one of the first stage that finds a fault; the later stages do not run.

  | # | Stage | Faults |
  | --- | --- | --- |
  | 1 | Size | `TooLarge` |
  | 2 | Encoding | `NotUtf8` |
  | 3 | YAML: the whole file, from its start to its end | `Empty`, `Syntax`, `SeveralDocuments`, `Anchor`, `Alias`, `Tag`, and `InvalidValue` for a root that is not a mapping |
  | 4 | Format: the field `format` of the root | `MissingField` for `format`, `InvalidValue`, `UnsupportedFormat` |
  | 5 | Fields and values: the file read into `Workflow` | `UnknownField`, `LaterField`, `MissingField`, `DuplicateKey`, `MergeKey`, `InvalidValue` |

  So a fault of the syntax on the last line is reported before an unknown field on the first one, a newer `format` before an unknown field, and a tag before a newer `format`.
- O2. Stage 3 reports the first fault that it meets when it reads the file from its start. A node that carries both a tag and an anchor fails with `Tag`.
- O3. Stage 5 reports the first fault in the order in which `serde` reads the file. The keys of a mapping are taken in the order of the file. A key that the mapping does not have fails at once, before its value is looked at and also when it is written twice. A key that the mapping has and that was already written fails with `DuplicateKey`, before its value is looked at. Otherwise the value is read to its end, with every fault inside it, before the next key. A missing field is found when the mapping ends: after every fault of its keys and values, and before anything that follows the mapping. Of several missing fields the first in the order of 011, R4 is reported.
- O4. A file has at most one fault of reading. For layer 1 of the preflight check this fixes the order that 016, B26 asks for: a file that fails to read has exactly one fault of layer 1, the fault of reading, because without a `Workflow` nothing can be validated; a file that reads has only the faults of 101 and 102, in their order. By G1 the same bytes give the same fault.

### 6.3 Size and encoding

- E1. A file of more than `MAX_WORKFLOW_BYTES` bytes fails with `TooLarge { bytes }`, where `bytes` is its length. Nothing else of it is looked at: 262,145 bytes `0xFF` fail with `TooLarge`. A file of exactly 262,144 bytes is not too large. `MAX_WORKFLOW_BYTES` is 262,144.
- E2. A file that is not valid UTF-8 fails with `NotUtf8 { offset }`. `offset` is the index, from 0, of the first byte that is not part of valid UTF-8, which is `valid_up_to()` of the error of `std::str::from_utf8`. A character that is cut off at the end of the file gives the offset of its first byte.
- E3. A file in UTF-16 or UTF-32 never reads. With a byte order mark it fails with `NotUtf8`: offset 0 for the marks `FF FE` and `FE FF`, offset 2 for `00 00 FE FF`. Without one, a file whose characters are all ASCII is valid UTF-8 with zero bytes in it and fails with `Syntax` at the first zero byte.
- E4. The byte order mark of UTF-8 (`EF BB BF`) at the start of the file is skipped: the file reads as without it, and a column on the first line does not count it. A byte order mark anywhere else fails with `Syntax`.
- E5. A line ends at LF, at CR LF and at a CR alone, and lines are counted so. A file need not end with a line break.

### 6.4 The YAML stage

- Y1. A file without content fails with `Empty`: a file of no bytes; of blanks and line breaks; of comments; of a byte order mark alone; of the marker `...` alone; and a file whose first document has no node, such as `---` alone, `---` followed by a comment, a directive followed by `---`, and `---` twice.
- Y2. A file that is not well-formed YAML fails with `Syntax { place, message }`. `place` is where the parser stopped and `message` is C(its description of the fault), by M3. Among others: a tab as indentation; a quote or a bracket that is not closed; a second `: ` in a plain value (`description: a: b`); a line that is indented less than the list it continues; a control character, wherever it stands, also in a comment and inside quotes (the characters below U+0020 except tab, LF and CR; U+007F; U+0080 to U+009F except U+0085; U+FFFE and U+FFFF); the directive `%YAML 2.0`; a value that starts with `%`, `@` or a backquote; a key of more than 1,024 characters.
- Y3. A second document in the file fails with `SeveralDocuments { place }`. `place` is where it starts: its `---`, or its first line when it follows `...` without one. This holds also when the second document is empty.
- Y4. An anchor fails with `Anchor { place }`, where `place` is its `&`: on a value, on a key, on a list and on a mapping. A `&` that starts a value and is followed by a blank (`probe: & echo`) fails the same way.
- Y5. An alias fails with `Alias { place }`, where `place` is its `*`. So does a `*` that starts a value, whatever follows: `cron: * * * * *`, `cron: */5 * * * *`, `run: *.txt`. A file with an anchor and an alias to it fails with `Anchor`, because the anchor comes first (O2).
- Y6. A tag fails with `Tag { place, tag }`, where `place` is the `!` that starts it and `tag` is the tag as written: `!!str`, `!env`, `!` alone, `!<tag:example.com,2000:x>`. It holds for a tag on a value, on a key, on a list and on a mapping. So a value that starts with `!` fails: `run: !important echo`. A tag that the parser itself refuses fails with `Syntax`: `!!` alone, a handle that no `%TAG` declares (`!e!x`), a character that a tag may not hold.
- Y7. A file whose root is not a mapping fails with `InvalidValue` at the place of the root: a list (also `[]`) with the message `a workflow file is a mapping of fields, and this one is a list`, a single value (also `~`) with `a workflow file is a mapping of fields, and this one is a single value`.
- Y8. These are not faults, and the file reads as YAML defines them: comments; `---` before the document and `...` after it; flow style (`{…}`, `[…]`); block scalars (`|`, `>`); quoted keys; the directives `%YAML 1.1`, `%YAML 1.2` and `%TAG` and a directive that YAML does not know, which change nothing, so `%YAML 1.1` does not make `yes` a boolean; a tab after a colon, inside a value and before a comment; the characters `&`, `*` and `!` inside quotes, inside a block scalar, in a comment, and anywhere in a plain value but at its start (`run: ls *.txt && echo !done &`); U+0085, U+2028 and U+2029, which are characters of a value and end no line.
- Y9. A merge key, a key written `<<` without quotes in a mapping that stage 5 reads, fails with `MergeKey { place }` at the key. A key written `"<<"` in quotes is an ordinary key and fails as an unknown field or as a parameter name.
- Y10. The reader sets no limit on nesting of its own. A file with more than 255 flow collections or more than 255 block collections inside each other fails with `Syntax`. A file that is nested less deep than that, and deeper than the format, fails in stage 5 with the fault of the place where it leaves the format: `description: [[[[1]]]]` fails with `InvalidValue` at the first `[`, and the same value under an unknown field fails with `UnknownField`.

### 6.5 The format version

- F1. Stage 4 looks at the root mapping alone and takes the value of its first key that is the text `format`, with or without quotes. It runs when stage 3 found nothing, and before any other field is judged, wherever `format` stands in the file.
- F2. A root without such a key fails with `MissingField { place, field: "format" }`, where `place` is the start of the root mapping. A `format` inside another mapping does not count.
- F3. The value must be a plain scalar, one written without quotes and not as a block, that is a whole number in decimal digits: `0`, or digits that do not start with `0`, with a value of at most 4,294,967,295. Anything else fails with `InvalidValue` at the place of the value, with one of these messages.

  | The value | Message |
  | --- | --- |
  | Nothing after the colon | `the format version must be a whole number such as 1, and this field has no value` |
  | A list | `the format version must be a whole number such as 1, and this is a list` |
  | A mapping | `the format version must be a whole number such as 1, and this is a mapping` |
  | A scalar in quotes or a block scalar, whatever its text: `"1"`, `'1'`, `"v1"` | `the format version must be a whole number such as 1, written without quotes` |
  | A plain scalar whose text is not such a number: `v1`, `1.0`, `-1`, `+1`, `01`, `00`, `0x1`, `0o1`, `1_0`, `true`, `~`, `null`, `4294967296`, `1 2` | `the format version must be a whole number such as 1, and this is ` + Q(the text) |

  This is stricter than 011, R7, by which the types alone read `0x1`, `0o1` and `+1` as version 1.
- F4. The number `0` and every number above 1 fail with `UnsupportedFormat { place, found }`, where `place` is the place of the value and `found` the number.
- F5. `format: 1` passes the stage, also with blanks around the value and with a comment after it. Stage 5 then reads the whole root, so a second `format` fails with `DuplicateKey`, whatever its value. When the first `format` is not `1`, the fault is that of F3 or F4.

### 6.6 Fields

- K1. A key that the mapping does not have fails with `UnknownField { place, field, allowed }`: `place` is the key, `field` its text, and `allowed` the fields of the mapping, in the order in which 011 defines them. The reader takes the list from the library and holds no copy of it.

  | Mapping | `allowed` |
  | --- | --- |
  | The workflow (the root) | `format`, `name`, `description`, `vars`, `params`, `schedule`, `concurrency`, `defaults`, `steps`, `on_success`, `on_failure`, `always`, `notify` |
  | `schedule` | `cron`, `timezone`, `enabled` |
  | `concurrency` | `max_runs`, `on_overlap` |
  | `defaults` | `timeout`, `retries` |
  | `retries`, in `defaults` and in a step | `attempts`, `delay`, `backoff` |
  | A step | `id`, `needs`, `workdir`, `run`, `timeout`, `retries`, `grace`, `secrets`, `pool`, `probe`, `check`, `safe_to_restart` |
  | `check` | `file`, `schema` |
  | A command of `on_success`, `on_failure`, `always`, `notify.failed` or `notify.recovered` | `workdir`, `run`, `timeout`, `secrets` |
  | `notify` | `mode`, `failed`, `recovered` |
  | A parameter | `type`, `choices`, `default`, `description` |

  The workflow version is not a field (concept, “Workflow version”): `version: 3` is an unknown field.
- K2. A key that is the `name` of an entry of `LATER_FIELDS`, in the mapping that is the `place` of that entry, fails with `LaterField { place, field, feature }` with the `name` and the `feature` of the entry. The mappings are the root for `Workflow`, `schedule` for `Schedule`, a step for `Step` and `notify` for `Notify`. The same name in any other mapping is an unknown field: `when` at the root and in a command, `catchup` in a step. The comparison is exact, so `When` is an unknown field.
- K3. A required field that the mapping does not have fails with `MissingField { place, field }`. `place` is the start of the mapping: its first key in block style, its `{` in flow style. The required fields are those of 011, R4: `format`, `name` and `steps` of the workflow; `id` and `run` of a step; `cron` of `schedule`; `run` of a command; `file` and `schema` of `check`; `type` and `default` of a parameter.
- K4. A key that is written a second time in one mapping fails with `DuplicateKey { place, key }`, where `place` is the second key. A key in quotes and the same key without are one key. It holds for the fields of every mapping and for the names of `params`.
- K5. A key is a single value. A key that looks like a number or a boolean is its text: `1: x` at the root is the unknown field `1`. A null key (`~: x`) fails with `InvalidValue` and the message of V1 for a text. A key that is a list or a mapping fails with `InvalidValue` and the message of V7 for a single value.

### 6.7 Values

Stage 5 reads with these options of `serde-saphyr`: no snippet in errors, a duplicate key is an error, a merge key is an error, strict booleans, no underscores in numbers, a number with a leading zero is text. Every other option is the default; `no_schema` stays off. What a value may be once it has reached its type is 011’s, R5 to R13 and Y1 to Y4. The messages below are the `message` of `InvalidValue`; its `place` is the value, with the exceptions that M2 names. “The value as written” is the text of the value as the file has it.

- V1. Null is written `~`, `null`, `Null`, `NULL` or as nothing after the colon. For an optional scalar or block it means absent (011, R5): `description`, `timezone`, `enabled`, `max_runs`, `on_overlap`, `timeout`, `attempts`, `delay`, `backoff`, `workdir`, `grace`, `pool`, `probe`, `safe_to_restart`, `mode`, a parameter’s `description`, and the blocks `schedule`, `concurrency`, `defaults`, `retries`, `check` and `notify`. For a required text (`name`, `id`, `run`, `cron`, `file`, `schema`) and for an item of `needs`, `secrets`, `vars` or `choices` it fails with `a text is expected here, and the value is empty or null`. For a list, a map, a step, a command or a parameter it fails with the message of V7. For `type`, which is required and one of a set of words, it fails with the message of V5 for the null as written, and for nothing after the colon with `"~"`. In quotes, `"null"`, `"~"` and `""` are text.
- V2. A text field takes every scalar that is not null as its text, exactly as written (011, Y1): `name: 123` is the name `123`, `description: true` the text `true`, `id: 007` the id `007`, `run: 1.50` the command `1.50`, `workdir: 2026-12-25` that text, `probe: yes` the command `yes`.
- V3. A boolean (`enabled`, `safe_to_restart`) is `true`, `True`, `TRUE`, `false`, `False` or `FALSE`, without quotes. A value in quotes fails with `true or false is expected here, written without quotes`. Every other scalar fails with `true or false is expected here, not ` + Q(the value as written): `yes`, `no`, `on`, `off`, `y`, `n`, `Yes`, `tRuE`, `1`, `0`.
- V4. A whole number (`max_runs`, `attempts`, `backoff`) is written in decimal digits, without quotes. The library also takes a leading `+` and the forms `0x10`, `0X10`, `0o17` and `0b11`, and no option switches them off. A value in quotes fails with `a whole number is expected here, written without quotes`. Every other scalar that is not such a number fails with `a whole number is expected here, not ` + Q(the value as written): a negative number, a number with a fraction or an exponent, `1_000`, `010`, `00`, a number above 4,294,967,295, other text. Zero, also written `+0` or `0x0`, fails with `a whole number from 1 is expected here, not 0`.
- V5. `on_overlap` is `skip` or `queue`, `mode` is `extend` or `replace`, `type` is `string`, `number`, `bool` or `choice`, with or without quotes. Another scalar, also the same word in another case, fails with Q(the scalar) + ` is not one of ` + the allowed words joined with `, `. A list fails with the message of V7 for a single value. The library also reads a mapping whose only key is one of the words and has no value, `on_overlap: {skip: }`, as that word (assumption A8); when the key is another word it fails as that word does, and when the key has a value it fails with the message of V7 for a single value.
- V6. A name and a duration that break the rule of their type fail with C(the `Display` text of the typed error of the contracts): `name`, `id`, an item of `needs`, `pool`, an item of `secrets` or `vars`, a key of `params`, and `timeout`, `grace` and `delay`.
- V7. A value of the wrong shape fails with `a mapping is expected here` (a scalar, a list or null where a block, `params`, a parameter, a step or a command is expected), `a list is expected here` (a scalar, a mapping or null where a list is expected) or `a single value is expected here, not a list or a mapping`.
- V8. The `default` of a parameter keeps the kind in which it is written. `true`, `True`, `TRUE`, `false`, `False` and `FALSE` are booleans. A whole number in decimal digits with an optional sign, and the forms `0x10`, `0o17` and `0b11`, are whole numbers, from −9,223,372,036,854,775,808 to 18,446,744,073,709,551,615. A number with a fraction or an exponent is a number with a fraction. Every other plain scalar is text, among them `yes`, `no`, `on`, `010`, `1_000`, `2026-12-25`, `12:30`, `10m`, `NaN` and `inf`. A value in quotes and a block scalar are always text. Null, a list and a mapping fail with `expected a parameter value: a string, a number or a boolean, not ` + `null`, `a list` or `a mapping`. `.inf`, `-.inf`, `.nan` and a number too large for a fraction, such as `1e400`, fail with `the number ` + Q(the value as written) + ` is not finite`. A whole number outside the range above fails with `InvalidValue` at the value, with C(the text of the library) as its message. Whether the kind fits the `type` is 101’s question.
- V9. A fault of the library that the statements above do not name fails with `InvalidValue` and the message `not valid here: ` + C(the text that the library has for users). Two are known: `on_overlap: {skip: ~, queue: ~}` and `on_overlap: {}`.

### 6.8 Messages

- M1. The `Display` text of a `ParseError` is one sentence, in this form. `{place}` is the `Display` text of the place, `line L, column C`.

  | Variant | `Display` |
  | --- | --- |
  | `TooLarge` | `the workflow file has {bytes} bytes, and a workflow file has at most 262144` |
  | `NotUtf8` | `the workflow file is not UTF-8 text: the first byte that is not valid is at offset {offset}` |
  | `Empty` | `the workflow file is empty: it has no fields` |
  | `Syntax` | `{place}: invalid YAML: {message}` |
  | `SeveralDocuments` | `{place}: a second YAML document starts here, and a workflow file holds one` |
  | `Anchor` | `{place}: a value that starts with & must be in quotes: a workflow file has no anchors` |
  | `Alias` | `{place}: a value that starts with * must be in quotes: a workflow file has no aliases` |
  | `Tag` | `{place}: the tag ` + Q(`tag`) + ` is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes` |
  | `MergeKey` | `{place}: the merge key << is not allowed: a workflow file has no merge keys` |
  | `UnsupportedFormat` | `{place}: ` + the `Display` text of `FormatVersionError::Zero` when `found` is 0, and of `FormatVersionError::Unsupported { found, newest: 1 }` otherwise |
  | `UnknownField` | `{place}: unknown field ` + Q(`field`) + `: the fields here are ` + `allowed` joined with `, ` |
  | `LaterField` | `{place}: the field {field} belongs to {feature}, which this version of Pero does not have` |
  | `MissingField` | `{place}: the field {field} is missing` |
  | `DuplicateKey` | `{place}: the key ` + Q(`key`) + ` is written twice` |
  | `InvalidValue` | `{place}: {message}` |

- M2. A place counts lines and columns from 1. A column counts characters, not bytes: a tab is one, a character outside ASCII is one, and the byte order mark at the start is none. `place()` is `None` for `TooLarge`, `NotUtf8` and `Empty` and `Some` of the field `place` for every other variant. The place of a value is its first character; for a value in quotes that is the quote, and for a block scalar the first character of its text. For a field with nothing after its colon it is the colon, and for a list item with nothing after its `-` the position after the `-`. Two faults are reported by the library at the key of the field and not at its value: a zero of V4, and a `default` that is null or a list. A fault of stage 5 for which the library names no place has the place of the root mapping; no such file is known.
- M3. No `Display` text holds a line break or another control character, and none repeats more of the file than this:
  - Q(v) is a value in quotes, cut short. The debug form that Rust gives a `str` (`{:?}`) writes a text in double quotes, with `"` and `\` behind a backslash and every character that Rust does not print as an escape, as in `"my field\n"`. Q(v) is that form of p, where p is the longest start of v whose form has at most 64 characters between its quotes; when p is not the whole of v, `...` follows the closing quote. So an escape is never cut in two: 900 letters `k` give 64 of them, 400 characters `"` give 32, and 400 characters U+2028 give 8.
  - A `message` that the reader takes from the parser, from the library or from a contract error is C(that text): the text without the full stops at its end, with every control character and U+2028 and U+2029 written as Rust’s `char::escape_default` writes it, then cut to its first 300 characters, with `...` after them when it was longer.
- M4. No `Display` text has more than 400 characters, whatever the file holds, which is under the 512 of `MAX_MESSAGE_CHARS` of the API. Q(v) has at most 69 characters and C of a text at most 303.
- M5. Every `Display` text starts with `line ` or with `the workflow file ` and in lower case. It does not end with a full stop; the only text that ends with one is a text that ends with the `...` of a cut. By the design rule that a workflow file holds no secret value, a message repeats only what the file itself says.

### 6.9 Bounds

- L1. The reader expands nothing: no alias and no merge is resolved, so what it builds is bounded by the size of the file, and every file of at most `MAX_WORKFLOW_BYTES` bytes gives a result. The files of the second table of section 3 give the results named there.

### 6.10 The skeleton

- S1. The workflow files of the skeleton read as before: HELLO and the files `fail`, `env`, `ps` and `noop` of 020, and the files of the unit tests of `crates/pero`. Its file `bad` fails, now with `UnknownField` for `color`. The 43 frozen tests of 020 keep passing.
- S2. `crates/pero` builds without a change: it calls `pero_workflow::parse(&str)` and looks only at `Ok` or `Err`.

## 7. Examples

`HELLO` is the file of 020, section 7:

```yaml
format: 1
name: hello
steps:
  - id: hello
    run: echo hello > hello.txt
    timeout: 1m
```

`W(top, step)` is the text `"format: 1\nname: w\n"` + `top` + `"steps:\n  - id: a\n    run: echo\n"` + `step`. So `W("", "")` has five lines, a `top` starts on line 3 and a `step` on line 6. The files are written as Rust string literals. `{WF}` and `{ST}` stand for the `allowed` lists of the workflow and of a step, joined with `, `. Where a row names only a message, the variant is `InvalidValue`.

Stages 1 and 2:

| # | File | Result |
| --- | --- | --- |
| Ex1 | 262,145 bytes `#` | `TooLarge { bytes: 262145 }`: `the workflow file has 262145 bytes, and a workflow file has at most 262144` |
| Ex2 | `b"format: 1\nname: w\ndescription: caf\xe9\nsteps: []\n"` | `NotUtf8 { offset: 34 }`: `the workflow file is not UTF-8 text: the first byte that is not valid is at offset 34` |
| Ex3 | `b"format: 1\nname: w\ndescription: \xd0"` | `NotUtf8 { offset: 31 }` |
| Ex4 | The bytes `FF FE 66 00 6F 00` | `NotUtf8 { offset: 0 }` |
| Ex5 | HELLO in UTF-16, low byte first, without a byte order mark | `Syntax` at(1, 2) |

Stage 3:

| # | File | Result |
| --- | --- | --- |
| Ex6 | `""`, `"# nothing\n"`, `"---\n"` | `Empty`: `the workflow file is empty: it has no fields` |
| Ex7 | `"- a\n- b\n"` | at(1, 1): `line 1, column 1: a workflow file is a mapping of fields, and this one is a list` |
| Ex8 | `"hello\n"` | at(1, 1): `line 1, column 1: a workflow file is a mapping of fields, and this one is a single value` |
| Ex9 | `"format: 1\nname: \"w\nsteps: []\n"` | `Syntax` at(2, 7): `line 2, column 7: invalid YAML: unclosed quote` |
| Ex10 | `"format: 1\nname: w\nsteps:\n\t- id: a\n"` | `Syntax` at(4, 2): `line 4, column 2: invalid YAML: tabs disallowed within this context (block indentation)` |
| Ex11 | `"format: 1\nname: w\nsteps:\n  - id: a\n   run: echo\n"` | `Syntax` at(5, 4): `line 5, column 4: invalid YAML: while parsing a block collection, did not find expected '-' indicator` |
| Ex12 | `"format: 1\nname: w\ndescription: a: b\nsteps: []\n"` | `Syntax` at(3, 15): `line 3, column 15: invalid YAML: mapping values are not allowed in this context` |
| Ex13 | `"format: 1\ncolor: blue\nname: \"w\nsteps: []\n"` | `Syntax` at(3, 7): the unknown field of line 2 is not reported |
| Ex14 | `"format: 1\nname: w\ndescription: a\u{1b}b\nsteps: []\n"` | `Syntax` at(3, 14) |
| Ex15 | `HELLO` + `"---\n"` + `HELLO` | `SeveralDocuments` at(7, 1): `line 7, column 1: a second YAML document starts here, and a workflow file holds one` |
| Ex16 | `W("", "    workdir: &dir tasks\n")` | `Anchor` at(6, 14): `line 6, column 14: a value that starts with & must be in quotes: a workflow file has no anchors` |
| Ex17 | `W("defaults: &d\n  timeout: 1m\n", "    retries: *d\n")` | `Anchor` at(3, 11) |
| Ex18 | `W("", "    workdir: *dir\n")` | `Alias` at(6, 14) |
| Ex19 | `W("schedule:\n  cron: * * * * *\n", "")` | `Alias` at(4, 9): `line 4, column 9: a value that starts with * must be in quotes: a workflow file has no aliases` |
| Ex20 | `W("schedule:\n  cron: */5 * * * *\n", "")` | `Alias` at(4, 9) |
| Ex21 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: *.txt\n"` | `Alias` at(5, 10) |
| Ex22 | `W("", "    workdir: !!str 1\n")` | `Tag` at(6, 14), tag `!!str`: `line 6, column 14: the tag "!!str" is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes` |
| Ex23 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: !important echo\n"` | `Tag` at(5, 10), tag `!important` |
| Ex24 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: &x !!str echo\n"` | `Tag` at(5, 13), tag `!!str`: the tag, not the anchor |
| Ex25 | `"format: 2\nname: !!str w\nsteps: []\n"` | `Tag` at(2, 7): the tag, not the format |
| Ex26 | `"format: 1\nname: w\ndescription: "` + 300 times `[` + `1` + 300 times `]` + `"\nsteps: []\n"` | `Syntax` at(3, 269), the 256th bracket: `line 3, column 269: invalid YAML: recursion limit exceeded` |
| Ex27 | The same with 20 brackets | at(3, 14): `line 3, column 14: a single value is expected here, not a list or a mapping` |

Stage 4:

| # | File | Result |
| --- | --- | --- |
| Ex28 | `"name: w\nsteps: []\n"` | `MissingField` at(1, 1), field `format`: `line 1, column 1: the field format is missing` |
| Ex29 | `"format: 2\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 2: `line 1, column 9: format version 2 is newer than this version of Pero reads (up to 1)` |
| Ex30 | `"color: blue\nname: w\nsteps: []\nformat: 2\n"` | `UnsupportedFormat` at(4, 9), found 2: the unknown field of line 1 is not reported |
| Ex31 | `"format: 0\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 0: `line 1, column 9: format version 0 is not valid: versions start at 1` |
| Ex32 | `"format: v1\nname: w\nsteps: []\n"` | at(1, 9): `line 1, column 9: the format version must be a whole number such as 1, and this is "v1"` |
| Ex33 | `"format: \"1\"\nname: w\nsteps: []\n"` | at(1, 9): `line 1, column 9: the format version must be a whole number such as 1, written without quotes` |
| Ex34 | `"format: 0x1\nname: w\nsteps: []\n"` | at(1, 9): `… and this is "0x1"` |
| Ex35 | `"format:\nname: w\nsteps: []\n"` | at(1, 7): `line 1, column 7: the format version must be a whole number such as 1, and this field has no value` |
| Ex36 | `"format: [1]\nname: w\nsteps: []\n"` | at(1, 9): `… and this is a list` |
| Ex37 | `"format: 1\nformat: 2\nname: w\nsteps: []\n"` | `DuplicateKey` at(2, 1), key `format`: `line 2, column 1: the key "format" is written twice` |
| Ex38 | `"name: w\nsteps: []\nformat: 1\n"` | Reads: the name is `w`, there are no steps |

Stage 5, fields:

| # | File | Result |
| --- | --- | --- |
| Ex39 | `W("color: blue\n", "")` | `UnknownField` at(3, 1), field `color`: `line 3, column 1: unknown field "color": the fields here are format, name, description, vars, params, schedule, concurrency, defaults, steps, on_success, on_failure, always, notify` |
| Ex40 | `W("", "    timout: 1m\n")` | `UnknownField` at(6, 5), field `timout`: `line 6, column 5: unknown field "timout": the fields here are id, needs, workdir, run, timeout, retries, grace, secrets, pool, probe, check, safe_to_restart` |
| Ex41 | `W("schedule:\n  cron: \"0 3 * * *\"\n  tz: UTC\n", "")` | `UnknownField` at(5, 3), field `tz`: `line 5, column 3: unknown field "tz": the fields here are cron, timezone, enabled` |
| Ex42 | `W("", "    when: x\n")` | `LaterField` at(6, 5), field `when`, feature `branching`: `line 6, column 5: the field when belongs to branching, which this version of Pero does not have` |
| Ex43 | `W("schedule:\n  cron: \"0 3 * * *\"\n  catchup: true\n", "")` | `LaterField` at(5, 3), field `catchup`, feature `catch-up` |
| Ex44 | `W("run_after:\n  workflows: [a]\n", "")` | `LaterField` at(3, 1), field `run_after`: `line 3, column 1: the field run_after belongs to running after another workflow, which this version of Pero does not have` |
| Ex45 | `W("notify:\n  stalled:\n    - run: echo\n", "")` | `LaterField` at(4, 3), field `stalled`, feature `the stalled notification` |
| Ex46 | `W("when: x\n", "")` | `UnknownField` at(3, 1), field `when`, allowed `{WF}` |
| Ex47 | `W("on_success:\n  - run: echo\n    when: x\n", "")` | `UnknownField` at(5, 5), field `when`: `line 5, column 5: unknown field "when": the fields here are workdir, run, timeout, secrets` |
| Ex48 | `"format: 1\nsteps: []\n"` | `MissingField` at(1, 1), field `name`: `line 1, column 1: the field name is missing` |
| Ex49 | `"format: 1\nname: w\nsteps:\n  - id: a\n"` | `MissingField` at(4, 5), field `run` |
| Ex50 | `"format: 1\nname: w\nname: v\nsteps: []\n"` | `DuplicateKey` at(3, 1), key `name`: `line 3, column 1: the key "name" is written twice` |
| Ex51 | `W("params:\n  a: {type: string, default: x}\n  a: {type: string, default: y}\n", "")` | `DuplicateKey` at(5, 3), key `a` |
| Ex52 | `W("", "    <<: {timeout: 1m}\n")` | `MergeKey` at(6, 5): `line 6, column 5: the merge key << is not allowed: a workflow file has no merge keys` |
| Ex53 | `W("", "    \"<<\": 1\n")` | `UnknownField` at(6, 5), field `<<`, allowed `{ST}` |

Stage 5, values:

| # | File | Result |
| --- | --- | --- |
| Ex54 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run:\n"` | at(5, 8): `line 5, column 8: a text is expected here, and the value is empty or null` |
| Ex55 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: [echo, a]\n"` | at(5, 10): `line 5, column 10: a single value is expected here, not a list or a mapping` |
| Ex56 | `"format: 1\nname: w\nsteps: none\n"` | at(3, 8): `line 3, column 8: a list is expected here` |
| Ex57 | `W("schedule: \"0 3 * * *\"\n", "")` | at(3, 11): `line 3, column 11: a mapping is expected here` |
| Ex58 | `W("schedule:\n  cron: \"0 3 * * *\"\n  enabled: yes\n", "")` | at(5, 12): `line 5, column 12: true or false is expected here, not "yes"` |
| Ex59 | `W("", "    safe_to_restart: \"true\"\n")` | at(6, 22): `line 6, column 22: true or false is expected here, written without quotes` |
| Ex60 | `W("concurrency:\n  max_runs: many\n", "")` | at(4, 13): `line 4, column 13: a whole number is expected here, not "many"` |
| Ex61 | `W("concurrency:\n  max_runs: \"3\"\n", "")` | at(4, 13): `line 4, column 13: a whole number is expected here, written without quotes` |
| Ex62 | `W("concurrency:\n  max_runs: 1_000\n", "")` | at(4, 13): `… a whole number is expected here, not "1_000"` |
| Ex63 | `W("concurrency:\n  max_runs: 0\n", "")` | at(4, 3), the key: `line 4, column 3: a whole number from 1 is expected here, not 0` |
| Ex64 | `W("concurrency:\n  on_overlap: wait\n", "")` | at(4, 15): `line 4, column 15: "wait" is not one of skip, queue` |
| Ex65 | `W("", "    timeout: 30\n")` | at(6, 14): `line 6, column 14: duration "30" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d` |
| Ex66 | `"format: 1\nname: My Workflow\nsteps: []\n"` | at(2, 7): `line 2, column 7: the workflow name "My Workflow" has the character 'M' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit` |
| Ex67 | `W("params:\n  a:\n    type: string\n    default:\n", "")` | at(6, 5), the key: `line 6, column 5: expected a parameter value: a string, a number or a boolean, not null` |
| Ex68 | `W("params:\n  a:\n    type: number\n    default: .inf\n", "")` | at(6, 14): `line 6, column 14: the number ".inf" is not finite` |
| Ex69 | `W("concurrency:\n  on_overlap: {skip: ~, queue: ~}\n", "")` | at(4, 25): a message that starts with `not valid here: ` |

Files that read:

| # | File | Result |
| --- | --- | --- |
| Ex70 | `HELLO` | The name is `hello`; one step with the id `hello`, the command `echo hello > hello.txt` and the timeout `1m`; every other field is absent or empty |
| Ex71 | `W("schedule:\n  cron: \"*/5 * * * *\"\n", "")` | The cron text is `*/5 * * * *` |
| Ex72 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: ls *.txt && echo !done &\n"` | The command is `ls *.txt && echo !done &` |
| Ex73 | `"format: 1\nname: 123\ndescription: true\nsteps:\n  - id: 007\n    run: 1.50\n    workdir: 2026-12-25\n    probe: yes\n"` | The name `123`, the description `true`, the id `007`, the command `1.50`, the working directory `2026-12-25`, the probe `yes` |
| Ex74 | `"format: 1\nname: w\ndescription:\nschedule: ~\nconcurrency: null\nsteps:\n  - id: a\n    run: echo\n    timeout: ~\n    pool:\n    check:\n"` | Equal to the value of `W("", "")` |
| Ex75 | `"format: 1\nname: w\nparams:\n  a: {type: bool, default: yes}\n  b: {type: string, default: 010}\n  c: {type: number, default: 1_000}\n  d: {type: number, default: 0x1F}\n  e: {type: bool, default: True}\n  f: {type: number, default: 1.50}\nsteps: []\n"` | The defaults are the text `yes`, the text `010`, the text `1_000`, the whole number 31, the boolean `true` and the number 1.5 |
| Ex76 | `W("concurrency:\n  max_runs: 0x10\n", "")` | `max_runs` is 16 |
| Ex77 | `W("concurrency:\n  on_overlap: {skip: ~}\n", "")` | `on_overlap` is `skip` (A8) |
| Ex78 | `"\u{feff}"` + `HELLO` with every `\n` replaced by `\r\n` | Equal to the value of `HELLO` |
| Ex79 | `"%YAML 1.2\n---\n"` + `HELLO` + `"...\n"` | Equal to the value of `HELLO` |
| Ex80 | `"{format: 1, name: w, steps: [{id: a, run: echo}]}\n"` | Equal to the value of `W("", "")` |

Bounds of a message:

| # | File | Result |
| --- | --- | --- |
| Ex81 | `W(k + ": 1\n", "")`, where `k` is 900 times `k` | `UnknownField` at(3, 1) with the whole key in `field`. `Display`: `line 3, column 1: unknown field "` + 64 times `k` + `"...: the fields here are {WF}` |
| Ex82 | `"format: 1\nname: "` + 3,000 times `A` + `"\nsteps: []\n"` | `InvalidValue` at(2, 7). `message` has 303 characters: `the workflow name "`, 281 times `A` and `...` |
| Ex83 | `W("\"my field\\n\": 1\n", "")` | `UnknownField` at(3, 1), `field` is `my field` and a line break. `Display`: `line 3, column 1: unknown field "my field\n": the fields here are {WF}`, with a backslash and an `n` |

The texts after `invalid YAML: ` are those of `granit-parser` 3.1.1 and are given for information: no test compares them (section 8).

## 8. Tests

- The acceptance tests are in a new test binary, `tests/acceptance/tests/workflow_parse/`, with a `main.rs` as the other folders have. They call `pero_workflow::parse_bytes` and `pero_workflow::parse` in process on byte strings that the test source holds. They start no `pero` process and use no clock, no temporary folder and no harness of 020.
- `tests/acceptance/Cargo.toml` gets one line under `[dev-dependencies]`: `pero-workflow = { workspace = true }`. `Cargo.lock` then gets `"pero-workflow"` in the dependency list of `pero-acceptance`. Both lines stand next to the lines that 110, 120 and 130 add for their crates, so a merge with main conflicts there; the answer is to keep every line, in alphabetical order.
- For G4 the tests need the document sets of the 011 tests. The test author includes `tests/acceptance/tests/contracts_workflow/support.rs` by path, with `#[path]` and `#[allow(dead_code, unused_imports)]`, or copies the sets; the file is frozen and is only read.
- A test compares a fault in full: the value of the `ParseError` with `assert_eq!`, `place()`, and the `Display` text. Three kinds of text are never compared, because they belong to the library and change with its version: the `message` of a `Syntax` fault, what follows `not valid here: ` (V9), and the message for a whole number that is too large for a `default` (V8). For these a test checks the variant, the place, that the message is not empty, and the form and the bounds of M1 to M5.
- No test measures time. The files of L1 are read and their result is compared; that they end at all is the test.
- The unit tests of the crate cover what cannot be reached from outside: the place of a fault for which the library names none, a duplicate key for which the library names no key, a fault of the syntax that only stage 5 would see, the cut of Q and of a message at exactly 64 and 300 characters.

## 9. Dependencies

No new dependency, and no change in `crates/pero-workflow/Cargo.toml`: the crate keeps `pero-contracts`, `serde-saphyr` and `thiserror`.

The YAML stage uses the parser through `serde_saphyr::granit_parser`, which `serde-saphyr` exports with its feature `deserialize`, the feature the workspace turns on. `granit-parser` is already in `Cargo.lock` as a dependency of `serde-saphyr`; no `Cargo.toml` names it. The only change of `Cargo.lock` in this task is the line of section 8.

## 10. Implementation notes

Not normative. This is what the prototype of the design used, written down so that the developer need not find it again; the statements of section 6 decide.

- Stages 3 and 4 are one pass over the events of the parser. `serde_saphyr::granit_parser::Parser::new_from_str_with_options(text, options)`, with `Options::default()` and `emit_anchor_events = true`, is an iterator of `Result<(Event, Span), ScanError>`. The variants of `Event` and of `ScalarStyle` are each `#[non_exhaustive]`, so a pattern needs `{ .. }`.
- A tag is the field `tag` of the events `Scalar`, `SequenceStart` and `MappingStart`: `tag.original()` is the tag as written and `span.tag_start` its place. An anchor is the event `Anchor`, which comes right after the event of its node and whose span starts at the `&`. An alias is the event `Alias`. A second `DocumentStart` is a second document. A scalar with the style `ScalarStyle::Plain { implicit: true }` is a node that is not written: the root of an empty document, or a field with nothing after its colon. `span.start.line()` counts from 1 and `span.start.col()` from 0, in characters.
- A `ScanError` has `marker()`, `kind()` and `info()`. The kinds `ErrorKind::UnknownAnchor` and `ErrorKind::MissingAnchorOrAliasName` are the faults of Y4 and Y5; for the second, the character at the byte offset of the marker, `&` or `*`, says which. Every other kind is `Syntax` with `info()` as the message.
- Stage 5 is `serde_saphyr::from_str_with_options::<Workflow>(text, options)`. The options are fields set after `Options::default()`: `with_snippet = false`, `duplicate_keys = DuplicateKeyPolicy::Error`, `merge_keys = MergeKeyPolicy::Error`, `strict_booleans = true`, `allow_numeric_underscores = false`, `leading_zero_numbers_as_strings = true`.
- Of an error of the library, `original_error()` gives the variant, `location()` the line and the column, both from 1 and in characters, and `location()?.span()` the byte offset and the byte length of the value, which is where “the value as written” comes from: for a value in quotes the span holds the quotes.
- `serde_saphyr::Error` is `#[non_exhaustive]`, so the match over it has a last arm, and that arm is V9.

| Variant of `serde_saphyr::Error` | Fault |
| --- | --- |
| `SerdeUnknownField { field, expected }` | K1, or K2 when `later_field(field)` names the mapping. The mapping is known by its fields: `expected` holds `steps` in the workflow, `cron` in `schedule`, `id` in a step and `recovered` in `notify` |
| `SerdeMissingField { field }` | K3 |
| `DuplicateMappingKey { key }` | K4. `key` is an `Option`; no file is known for which it is `None`, and the fault then has an empty `key` |
| `MergeKeyNotAllowed` | Y9 |
| `ExternalMessage { msg }` | `Syntax` with C(`msg`). Not reached by a file that passed stage 3 |
| `Message { msg }` | V6, and the number that is too large of V8: the message is C(`msg`) |
| `NullIntoString` | V1 |
| `Unexpected { expected }` with `"mapping start"`, `"sequence start"`, `"string scalar"` | V7: a mapping, a list, a single value |
| `InvalidBooleanStrict`, `InvalidScalar { ty: "boolean" }` | V3 |
| `InvalidScalar { ty }` with the name of a whole number type, `NumericUnderscoresDisabled` | V4 |
| `SerdeInvalidValue { expected }` where `expected` starts with `a nonzero ` | The zero of V4 |
| Other `SerdeInvalidType { unexpected, expected }` and `SerdeInvalidValue` | C(`expected {expected}, not {unexpected}`), where `unit value` is written `null`, `sequence` `a list` and `map` `a mapping`: the null, the list and the mapping of V8 |
| `SerdeUnknownVariant { variant, expected }` | V5 |
| `ExternallyTaggedEnumExpectedScalarOrMapping`, `UnexpectedValueForUnitEnumVariant` | The single value of V5 |
| `NonFiniteFloat { value }` | V8 |
| Anything else | V9, with the text of `serde_saphyr::UserMessageFormatter` (the trait `MessageFormatter`, `format_message`) |

## 11. Notes for other tasks

- 101: the line between the tasks is section 1.1. Call `parse_bytes` first and validate only its `Ok`; a file that fails to read has one fault and nothing to validate (O4). The reader sets no limit on the number of steps or parameters: a file at the size limit can hold about 17,000 steps (section 3). A `default` arrives with the kind of V8, so `default: yes` and `default: 010` are text and `default: 0x1F` is the number 31; the message for a default that does not match its type should say to put a text in quotes (011, note for 101).
- 102: `schedule.cron` and `schedule.timezone` arrive as text. A cron expression that starts with `*` and has no quotes never arrives: it fails in the reader with `Alias` (Y5). `cron: 0 3 * * *` without quotes reads.
- 220: a fault of reading becomes one finding of the layer `file`, without a step, whose message is the `Display` text of the `ParseError`, unchanged. Read a file of a folder with `parse_bytes`; the text of a request with `parse`.
- 131 and 220: compare the length of a file with `MAX_WORKFLOW_BYTES` before reading it into memory. `parse_bytes` checks again. The reader does not know the name of a file (D16).
- Contracts, not needed by this task: the enums of the workflow file read the mapping form `on_overlap: {skip: }` (A8). An enum that reads only a word would close it. Level P3.
- The person’s open decision on null read as absent (011, design review 1, finding 4): the reader keeps what 011 fixed (V1). If null on `pool`, `check` or `timeout` is to be a fault, it is a change of the contract types, and the reader then reports it through V1 without a change here.

## 12. Files this task may touch

- `crates/pero-workflow/src/**`
- `tasks/100-workflow-parse/**`
- `docs/open-questions.md`, the section `## 100-workflow-parse` only
- By the acceptance test author: `tests/acceptance/tests/workflow_parse/**`, one line in `tests/acceptance/Cargo.toml`, one line in `Cargo.lock`

Nothing else is needed: `crates/pero` and the frozen tests of 020 stay as they are (S1, S2).

## 13. Split

None. The task is one module of a library with its tests and fits one pull request.

## 14. Assumptions

Each is also in `docs/open-questions.md`, under `## 100-workflow-parse`.

- A1. A workflow file has at most 262,144 bytes.
- A2. Format 1 has no anchors, no aliases, no merge keys and no tags, and a file holds one document.
- A3. A read reports one fault, the first in the order of O1 to O3, not all faults of the file.
- A4. `format` is judged before every other field and is written as a plain decimal number; `0x1`, `+1`, `01` and `"1"` are faults.
- A5. Only `true` and `false`, in the three spellings of V3, are booleans; `1_000` and `010` are not numbers. The forms `0x10`, `0o17`, `0b11` and a leading `+` stay numbers, because the library cannot switch them off. A whole number in a `default` is read from −9,223,372,036,854,775,808 to 18,446,744,073,709,551,615.
- A6. A `ParseError` has no source: its `Display` text is the whole finding, and the text of the library is carried inside it where it is used at all.
- A7. A fault names a line and a column. It names no path of fields and no step, so a finding of reading has no step.
- A8. The mapping form of a word, `on_overlap: {skip: }`, reads as the word. The reader holds no copy of the fields and their types, so it cannot refuse it; an enum that reads only a word is a change of the contract types.
- A9. The byte order mark of UTF-8 at the start of a file is accepted, and so are the directives `%YAML 1.1`, `%YAML 1.2`, `%TAG` and unknown ones, which change nothing.
- A10. A field of a later wave has its own message only at its place; elsewhere it is an unknown field.
- A11. The message for an unknown field lists the fields that the mapping has.
- A12. A file in UTF-16 or UTF-32 without a byte order mark fails as a fault of the syntax at its first zero byte, not as `NotUtf8`.
- A13. The reader has no limit on nesting of its own, and none on the number of steps or parameters. The limits of the parser, 255 levels of nesting and 1,024 characters in a key, are reported as faults of the syntax.
- A14. An empty file is a fault of its own, `Empty`, and not a missing `format`.
