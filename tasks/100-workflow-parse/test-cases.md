# 100-workflow-parse: test cases

Design pass 1, iteration 1. The statements are those of `spec.md`, section 6.

## Conventions

- The starting state of every case is one byte string, the file. Nothing else exists: no daemon, no clock, no folder, no environment. The action is `pero_workflow::parse_bytes(file)` unless the case names another.
- Kind **A** is an acceptance test, in `tests/acceptance/tests/workflow_parse/`, written from the specification and frozen. Kind **U** is a unit test inside `crates/pero-workflow`, for what cannot be reached through the public interface. Kind **I** is checked by the integration step with `scripts/check.sh`.
- `HELLO` and `W(top, step)` are those of the specification, section 7. Files are written as Rust string literals. `at(l, c)` is `Place { line: l, column: c }`. `{WF}` and `{ST}` are the `allowed` lists of the workflow and of a step, as in K1.
- “Reads as X” means that the result is `Ok` and equal to the result for the file X. “Reads” alone means `Ok`.
- A fault is compared in full: the `ParseError` value with `assert_eq!`, and its `Display` text where the case gives one. Where a case says “`Syntax` at(l, c)”, only the variant and the place are compared, and the message must not be empty: its words belong to the parser (specification, section 8). The same holds for “`InvalidValue` at(l, c), library text”.
- **The message rules.** Every `Err` of every case of kind A is also checked against M3, M4 and M5 by one helper: the `Display` text has at most 400 characters, holds no control character and no U+2028 or U+2029, starts with `line ` or `the workflow file `, and ends with a full stop only when it ends with `...`; `place()` is `None` exactly for `TooLarge`, `NotUtf8` and `Empty`; and for every other variant the text starts with `line {l}, column {c}: ` of that place.
- The document sets of 011 are the functions `valid_documents()`, `unchecked_documents()`, `invalid_documents()` and `later_documents()` and the constants `MIN`, `EXAMPLE`, `NULLS`, `SCALARS`, `LITERAL` and `FOLDED` of `tests/acceptance/tests/contracts_workflow/support.rs`.

## 1. General

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 1 | `HELLO` | `Ok`: format 1, name `hello`, one step with id `hello`, run `echo hello > hello.txt`, timeout `1m`; no description, no schedule, no concurrency, no defaults, no notify; `vars`, `params`, the three hook lists and the step’s `needs` and `secrets` are empty | G4, S1 | A |
| 2 | Each of the 17 documents of `VALID`, the 24 of `UNCHECKED` and the six named documents | `Ok`, equal to `serde_saphyr::from_str::<Workflow>` of the same text | G4, V1, V2 | A |
| 3 | Each of the 63 documents of `INVALID` | `Err`, with a place | G4 | A |
| 4 | Document i of `LATER`, for each of the ten | `LaterField` whose `field` and `feature` are `LATER_FIELDS[i].name` and `LATER_FIELDS[i].feature` | G4, K2 | A |
| 5 | `parse(text)` and `parse_bytes(text.as_bytes())` for `HELLO`, `W("color: blue\n", "")`, `""`, `"format: 2\nname: w\nsteps: []\n"`, the file of case 33 and every document of `VALID` and `INVALID` | The two results are equal | G2 | A |
| 6 | `parse_bytes` twice on each file of case 5 | The two results are equal | G1 | A |
| 7 | Every start `F[..n]` of each file F below, for n from 0 to its length, in bytes; and, for the files of at most 200 bytes, F with each single byte replaced by each of these 27 bytes: `{`, `[`, `]`, `}`, `:`, `-`, `#`, `&`, `*`, `!`, a vertical bar, `>`, `'`, `"`, `%`, `@`, `~`, `,`, `?`, a backslash, a blank, `1`, `<`, a tab, LF, `0x00` and `0xFF`. The files: `HELLO`; `EXAMPLE` of 011; `W("defaults: &d\n  timeout: 1m\n", "    retries: *d\n")`; `W("", "    workdir: !!str 1\n")`; `W("", "    <<: {timeout: 1m}\n")`; `"format: 1\nname: w\nparams:\n  a: {type: bool, default: yes}\n  b: {type: number, default: 0x1F}\nsteps: []\n"`; `"format: 1\nname: w\ndescription: \"привет \u{1f600}\"\nsteps:\n  - {id: a, run: \"echo привет\"}\n"` | No call panics. Every `Err` passes the message rules, and a second call on the same bytes gives an equal result | G1, G3, M3, M4, M5 | A |
| 8 | No file. A generic function with the bound `T: std::error::Error + std::fmt::Debug + Clone + PartialEq + Eq + Send + Sync + 'static` is called with `ParseError`; `Place` is checked for `Debug + Clone + Copy + PartialEq + Eq + PartialOrd + Ord + std::hash::Hash + std::fmt::Display` | It compiles | G5, section 5 | A |
| 9 | No file. One value of each of the fifteen variants, built by hand; `std::error::Error::source` of each | `None` for each | G5 | A |
| 10 | No file. `pero_workflow::MAX_WORKFLOW_BYTES` | `262_144` | E1 | A |

## 2. Size and encoding

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 11 | 262,145 bytes `#` | `TooLarge { bytes: 262145 }`; `the workflow file has 262145 bytes, and a workflow file has at most 262144` | E1, M1 | A |
| 12 | 262,145 bytes `0xFF` | `TooLarge { bytes: 262145 }` | E1, O1 | A |
| 13 | `HELLO` followed by line breaks up to exactly 262,144 bytes | Reads as `HELLO` | E1 | A |
| 14 | 262,144 bytes `0xFF` | `NotUtf8 { offset: 0 }` | E1, E2 | A |
| 15 | `b"format: 1\nname: w\ndescription: caf\xe9\nsteps: []\n"` | `NotUtf8 { offset: 34 }`; `the workflow file is not UTF-8 text: the first byte that is not valid is at offset 34` | E2, M1 | A |
| 16 | `b"format: 1\nname: w\ndescription: \xd0"` | `NotUtf8 { offset: 31 }` | E2 | A |
| 17 | `b"format: [\xff"` | `NotUtf8 { offset: 9 }`: not a fault of the syntax | O1, E2 | A |
| 18 | `HELLO` in UTF-16 after the mark `FF FE`; in UTF-16 with the high byte first after `FE FF`; in UTF-32 after `FF FE 00 00` | `NotUtf8 { offset: 0 }` each | E3 | A |
| 19 | `HELLO` in UTF-32 with the high byte first after `00 00 FE FF` | `NotUtf8 { offset: 2 }` | E3 | A |
| 20 | `HELLO` in UTF-16 without a mark, low byte first; the same in UTF-32 | `Syntax` at(1, 2) each | E3 | A |
| 21 | `HELLO` in UTF-16 without a mark, high byte first; the same in UTF-32 | `Syntax` at(1, 1) each | E3 | A |
| 22 | `"\u{feff}"` + `HELLO` | Reads as `HELLO` | E4 | A |
| 23 | `"\u{feff}format: 2\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 2: the mark is not counted | E4, M2 | A |
| 24 | `"\u{feff}color: 1\nformat: 1\nname: w\nsteps: []\n"` | `UnknownField` at(1, 1), field `color` | E4, M2 | A |
| 25 | `"format: 1\n\u{feff}name: w\nsteps: []\n"` | `Syntax` at(2, 1) | E4 | A |
| 26 | `HELLO` with every `\n` replaced by `\r\n`; by `\r` | Reads as `HELLO`, each | E5 | A |
| 27 | `"format: 1\r\nname: w\r\ncolor: blue\r\nsteps: []\r\n"`; `"format: 1\rname: w\rcolor: blue\rsteps: []\r"` | `UnknownField` at(3, 1), field `color`, each | E5, M2 | A |
| 28 | `"format: 1\nname: w\nsteps: []"`, without a line break at the end | Reads as the same file with one | E5 | A |

## 3. Order

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 29 | `"format: 1\ncolor: blue\nname: \"w\nsteps: []\n"` | `Syntax` at(3, 7): not the unknown field of line 2 | O1 | A |
| 30 | `"color: blue\nname: w\nsteps: []\nformat: 2\n"` | `UnsupportedFormat` at(4, 9), found 2: not the unknown field of line 1 | O1, F1 | A |
| 31 | `"format: 2\nname: !!str w\nsteps: []\n"` | `Tag` at(2, 7), tag `!!str`: not the format | O1 | A |
| 32 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: &x !!str echo\n"` | `Tag` at(5, 13), tag `!!str`: not the anchor | O2 | A |
| 33 | `W("schedule:\n  cron: *x\n", "    workdir: \"x\n")` | `Alias` at(4, 9): not the quote of line 7 | O2 | A |
| 34 | `W("defaults: &d\n  timeout: 1m\n", "    workdir: !!str x\n")` | `Anchor` at(3, 11): not the tag of line 8 | O2 | A |
| 35 | `W("description: &d x\n", "    workdir: *d\n")` | `Anchor` at(3, 14) | O2, Y5 | A |
| 36 | `W("color: 1\ncolor: 2\n", "")` | `UnknownField` at(3, 1), field `color`: not a duplicate key | O3 | A |
| 37 | `W("name: {a: b}\n", "")`; `"format: 1\nname: w\nsteps: []\nsteps: none\n"` | `DuplicateKey` at(3, 1), key `name`; `DuplicateKey` at(4, 1), key `steps`: the value is not looked at | O3, K4 | A |
| 38 | `W("description: [a]\ncolor: 1\n", "")` | `InvalidValue` at(3, 14), `a single value is expected here, not a list or a mapping` | O3 | A |
| 39 | `W("color: 1\ndescription: [a]\n", "")` | `UnknownField` at(3, 1), field `color` | O3 | A |
| 40 | `"format: 1\nname: w\nsteps:\n  - id: a\n  - id: b\n    run: echo\n    color: 1\n"` | `MissingField` at(4, 5), field `run`: the first step ends before the second begins | O3 | A |
| 41 | `"format: 1\nname: w\nsteps:\n  - id: a\ncolor: 1\n"` | `MissingField` at(4, 5), field `run` | O3 | A |
| 42 | `"format: 1\nname: w\ncolor: 1\nsteps:\n  - id: a\n"` | `UnknownField` at(3, 1), field `color` | O3 | A |
| 43 | `"format: 1\nname: w\nsteps:\n  - id: A B\n"` | `InvalidValue` at(4, 9), with the `Display` text of the error of `"A B".parse::<StepId>()` as its message: not the missing `run` | O3, V6 | A |
| 44 | `"format: 1\n"`; `"format: 1\nname: w\n"` | `MissingField` at(1, 1), field `name`; then field `steps` | O3, K3 | A |
| 45 | `"format: 1\nname: w\nsteps:\n  - {}\n"`; `"format: 1\nname: w\nsteps:\n  - run: echo\n"` | `MissingField` at(4, 5), field `id`, each | O3, K3 | A |
| 46 | `W("", "    check: {}\n")`; `W("", "    check: {schema: s.json}\n")` | `MissingField` at(6, 12), field `file`, each | O3, K3 | A |
| 47 | `W("params:\n  a: {}\n", "")`; `W("params:\n  a: {default: x}\n", "")`; `W("params:\n  a: {type: string}\n", "")` | `MissingField` at(4, 6): field `type`, `type`, `default` | O3, K3 | A |
| 48 | The file of case 29, twice | Equal results: one fault, the same one | O4, G1 | A |

## 4. The YAML stage

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 49 | `""`; `"  \n\n"`; `"# nothing\n"`; `"\u{feff}"`; `"...\n"`; `"---\n"`; `"--- # c\n"`; `"%YAML 1.2\n---\n"`; `"---\n---\n"` | `Empty` each; `the workflow file is empty: it has no fields` | Y1, M1 | A |
| 50 | `"format: 1\nname: \"w\nsteps: []\n"` | `Syntax` at(2, 7) | Y2 | A |
| 51 | `"format: 1\nname: w\nsteps:\n\t- id: a\n"` | `Syntax` at(4, 2) | Y2 | A |
| 52 | `"format: 1\nname: w\nsteps:\n  - id: a\n   run: echo\n"` | `Syntax` at(5, 4): not a missing `run` | Y2 | A |
| 53 | `"format: 1\nname: w\ndescription: a: b\nsteps: []\n"` | `Syntax` at(3, 15) | Y2 | A |
| 54 | `"format: 1\nname: w\nsteps: [\n"` | `Syntax` at(3, 8) | Y2 | A |
| 55 | `"format: 1\nname: w\ndescription: a{c}b\nsteps: []\n"` for c in U+0007, U+000B, U+000C, U+001B, U+007F, U+0080, U+009F, U+FFFE, U+FFFF | `Syntax` at(3, 14) each | Y2 | A |
| 56 | `"format: 1\nname: w\ndescription: \"a{c}b\"\nsteps: []\n"` and `"format: 1\nname: w\n# a{c}b\nsteps: []\n"` for c in U+0000, U+0007, U+001B, U+007F, U+009F | `Syntax` at(3, 16) and at(3, 4) | Y2 | A |
| 57 | `"%YAML 2.0\n---\nformat: 1\nname: w\nsteps: []\n"` | `Syntax` at(1, 1) | Y2 | A |
| 58 | `W("", "    workdir: {v}\n")` for v in `%x`, `@x`, `` `x` `` | `Syntax` at(6, 14) each | Y2 | A |
| 59 | `W(k + ": 1\n", "")` where k is 1,100 times `k`; where k is 1,024 times `k` | `Syntax` at(3, 1); `UnknownField` at(3, 1) with the whole key in `field` | Y2, K1 | A |
| 60 | `HELLO` + `"---\n"` + `HELLO`; `HELLO` + `"---\n"` | `SeveralDocuments` at(7, 1) each; `line 7, column 1: a second YAML document starts here, and a workflow file holds one` | Y3, M1 | A |
| 61 | `"format: 1\nname: w\nsteps: []\n...\nformat: 1\n"` | `SeveralDocuments` at(5, 1) | Y3 | A |
| 62 | `"format: 1\nname: w\ncolor: 1\nsteps: []\n---\nformat: 1\n"` | `SeveralDocuments` at(5, 1): not the unknown field | Y3, O1 | A |
| 63 | `W("", "    workdir: &dir tasks\n")` | `Anchor` at(6, 14); `line 6, column 14: a value that starts with & must be in quotes: a workflow file has no anchors` | Y4, M1 | A |
| 64 | `W("defaults: &d\n  timeout: 1m\n", "    retries: *d\n")`; `W("&k description: x\n", "")`; `W("", "    needs: &n [a]\n")` | `Anchor` at(3, 11); at(3, 1); at(6, 12) | Y4 | A |
| 65 | `W("", "    probe: & echo\n")`; `W("", "    probe: &\n")` | `Anchor` at(6, 12) each | Y4 | A |
| 66 | `W("", "    workdir: *dir\n")` | `Alias` at(6, 14); `line 6, column 14: a value that starts with * must be in quotes: a workflow file has no aliases` | Y5, M1 | A |
| 67 | `W("schedule:\n  cron: * * * * *\n", "")`; `W("schedule:\n  cron: */5 * * * *\n", "")` | `Alias` at(4, 9) each | Y5 | A |
| 68 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: *.txt\n"`; `W("", "    probe: *\n")`; `W("", "    probe: * x\n")`; `W("", "    needs: [*a]\n")` | `Alias` at(5, 10); at(6, 12); at(6, 12); at(6, 13) | Y5 | A |
| 69 | `W("", "    workdir: {v}\n")` for v in `!!str 1`, `!env x`, `! x`, `!`, `!<tag:example.com,2000:x> y`, `!important echo` | `Tag` at(6, 14) with the tag `!!str`, `!env`, `!`, `!`, `!<tag:example.com,2000:x>`, `!important`. For the first: `line 6, column 14: the tag "!!str" is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes` | Y6, M1 | A |
| 70 | `W("", "    !!str workdir: x\n")`; `W("", "    needs: !!seq [a]\n")`; `W("defaults: !!map {timeout: 1m}\n", "")` | `Tag` at(6, 5) `!!str`; at(6, 12) `!!seq`; at(3, 11) `!!map` | Y6 | A |
| 71 | `W("", "    workdir: !e!tag x\n")`; `W("", "    workdir: !!\n")` | `Syntax` at(6, 14) each | Y6 | A |
| 72 | `"- a\n- b\n"`; `"[]\n"` | `InvalidValue` at(1, 1), `a workflow file is a mapping of fields, and this one is a list` | Y7 | A |
| 73 | `"hello\n"`; `"~\n"`; `"format\n"`; `"\"format: 1\"\n"` | `InvalidValue` at(1, 1), `a workflow file is a mapping of fields, and this one is a single value` | Y7 | A |
| 74 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: ls *.txt && echo !done &\n"` | Reads; the command is `ls *.txt && echo !done &` | Y8 | A |
| 75 | `MIN` of 011 with the command written as a literal block: the line `    run: ` ends with a vertical bar and the next line is `      *x &y !z`; `W("", "    workdir: \"!x\"\n")`; `W("schedule:\n  cron: \"*/5 * * * *\"\n", "")`; `"format: 1\nname: w # &a *b !c\nsteps: []\n"` | Read: the command is `*x &y !z` and a line break; the working directory is `!x`; the cron text is `*/5 * * * *`; the name is `w` | Y8 | A |
| 76 | `"%YAML 1.2\n---\n"` + `HELLO` + `"...\n"`; `"%TAG !e! tag:example.com,2000:\n---\n"` + `HELLO`; `"%FOO bar\n---\n"` + `HELLO`; `HELLO` + `"...\n# done\n"` | Read as `HELLO`, each | Y8 | A |
| 77 | `"%YAML 1.1\n---\n"` + `W("schedule:\n  cron: x\n  enabled: yes\n", "")` | `InvalidValue` at(7, 12), `true or false is expected here, not "yes"` | Y8, V3 | A |
| 78 | `"{format: 1, name: w, steps: [{id: a, run: echo}]}\n"`; `"\"format\": 1\n'name': w\nsteps:\n  - \"id\": a\n    run: echo\n"` | Read as `W("", "")`, each | Y8, F1 | A |
| 79 | `"format:\t1\nname:\tw\nsteps: []\n"`; `"format: 1\t# c\nname: w\nsteps: []\n"`; `"format: 1\nname: w\ndescription: a\tb\nsteps: []\n"` | Read; the third has the description `a`, a tab, `b` | Y8 | A |
| 80 | `"format: 1\nname: w\ndescription: \"a\u{85}b\u{2028}c\u{2029}d\"\ncolor: blue\nsteps: []\n"`; the same without the line `color: blue` | `UnknownField` at(4, 1): the three characters end no line. Without the line it reads, and the description holds the three characters | Y8, M2 | A |
| 81 | `W("", "    <<: {timeout: 1m}\n")` | `MergeKey` at(6, 5); `line 6, column 5: the merge key << is not allowed: a workflow file has no merge keys` | Y9, M1 | A |
| 82 | `W("<<: {description: x}\n", "")`; `W("schedule:\n  <<: {cron: x}\n", "")`; `W("params:\n  <<: {type: string, default: x}\n", "")` | `MergeKey` at(3, 1); at(4, 3); at(4, 3) | Y9 | A |
| 83 | `W("", "    \"<<\": 1\n")`; `W("params:\n  \"<<\": {type: string, default: x}\n", "")` | `UnknownField` at(6, 5), field `<<`, allowed `{ST}`; `InvalidValue` at(4, 3), with the `Display` text of the error of `"<<".parse::<ParamName>()` as its message | Y9 | A |
| 84 | `"format: 1\nname: w\ndescription: "` + n times `[` + `1` + n times `]` + `"\nsteps: []\n"` for n = 4, 20 and 255 | `InvalidValue` at(3, 14), `a single value is expected here, not a list or a mapping` | Y10 | A |
| 85 | The file of case 84 with n = 256 and n = 300 | `Syntax` at(3, 269) each | Y10, Y2 | A |
| 86 | `"format: 1\nname: w\nsteps: []\n"` followed by 300 lines, line k being k − 1 blanks and `a:` | `Syntax` at(259, 256) | Y10 | A |
| 87 | `"format: 1\nname: w\ncolor: "` + 20 times `[` + `1` + 20 times `]` + `"\nsteps: []\n"` | `UnknownField` at(3, 1), field `color` | Y10, O3 | A |

## 5. The format version

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 88 | `"name: w\nsteps: []\n"` | `MissingField` at(1, 1), field `format`; `line 1, column 1: the field format is missing` | F2, M1 | A |
| 89 | `"{name: w, steps: []}\n"`; `"{}\n"`; `"Format: 1\nname: w\nsteps: []\n"`; `"name: w\nsteps: []\ndefaults:\n  format: 1\n"`; `"name: format\nsteps: []\n"` | `MissingField` at(1, 1), field `format`, each | F1, F2 | A |
| 90 | `"---\nname: w\nsteps: []\n"`; `"  name: w\n  steps: []\n"` | `MissingField`, field `format`, at(2, 1); at(1, 3) | F2, K3 | A |
| 91 | `"format: {v}\nname: w\nsteps: []\n"` for v in `v1`, `1.0`, `-1`, `+1`, `01`, `00`, `0x1`, `0o1`, `1_0`, `true`, `~`, `null`, `4294967296`, `1 2` | `InvalidValue` at(1, 9), `the format version must be a whole number such as 1, and this is "{v}"` | F3 | A |
| 92 | The file of case 91 for v in `"1"`, `'1'`, `"v1"`, `"2"` | `InvalidValue` at(1, 9), `the format version must be a whole number such as 1, written without quotes` | F3 | A |
| 93 | The format as a literal block: a first line `format: ` that ends with a vertical bar, then the lines `  1`, `name: w` and `steps: []` | `InvalidValue` at(2, 3), the message of case 92 | F3, M2 | A |
| 94 | `"format:\nname: w\nsteps: []\n"` | `InvalidValue` at(1, 7), `the format version must be a whole number such as 1, and this field has no value` | F3, M2 | A |
| 95 | `"format: [1]\nname: w\nsteps: []\n"`; `"format: {a: 1}\nname: w\nsteps: []\n"` | `InvalidValue` at(1, 9): `… and this is a list`; `… and this is a mapping` | F3 | A |
| 96 | `"format: 2\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 2; `line 1, column 9: format version 2 is newer than this version of Pero reads (up to 1)` | F4, M1 | A |
| 97 | `"format: 0\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 0; `line 1, column 9: format version 0 is not valid: versions start at 1` | F4, M1 | A |
| 98 | `"format: 4294967295\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 4294967295 | F3, F4 | A |
| 99 | `"name: w\nsteps: []\nformat: 1\n"`; `"format:   1  \nname: w\nsteps: []\n"`; `"format: 1 # one\nname: w\nsteps: []\n"` | Read as `"format: 1\nname: w\nsteps: []\n"`, each | F1, F5 | A |
| 100 | `"'format': 2\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 11), found 2 | F1 | A |
| 101 | `"name: w\ndefaults: {format: 1}\nsteps: []\nformat: 2\n"` | `UnsupportedFormat` at(4, 9), found 2 | F1 | A |
| 102 | `"format: 1\nformat: 2\nname: w\nsteps: []\n"`; `"format: 1\nformat: v1\nname: w\nsteps: []\n"` | `DuplicateKey` at(2, 1), key `format`, each; `line 2, column 1: the key "format" is written twice` | F5, K4 | A |
| 103 | `"format: 2\nformat: 1\nname: w\nsteps: []\n"`; `"format: v1\nformat: 1\nname: w\nsteps: []\n"` | `UnsupportedFormat` at(1, 9), found 2; `InvalidValue` at(1, 9), `… and this is "v1"` | F5 | A |

## 6. Fields

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 104 | `W("color: blue\n", "")` | `UnknownField` at(3, 1), field `color`, allowed `{WF}`; `line 3, column 1: unknown field "color": the fields here are format, name, description, vars, params, schedule, concurrency, defaults, steps, on_success, on_failure, always, notify` | K1, M1 | A |
| 105 | `W("", "    timout: 1m\n")` | `UnknownField` at(6, 5), field `timout`, allowed `{ST}`; `line 6, column 5: unknown field "timout": the fields here are id, needs, workdir, run, timeout, retries, grace, secrets, pool, probe, check, safe_to_restart` | K1, M1 | A |
| 106 | `W("schedule:\n  cron: \"0 3 * * *\"\n  tz: UTC\n", "")` | `UnknownField` at(5, 3), field `tz`, allowed `cron`, `timezone`, `enabled` | K1 | A |
| 107 | `W("concurrency: {max: 1}\n", "")` | `UnknownField` at(3, 15), field `max`, allowed `max_runs`, `on_overlap` | K1 | A |
| 108 | `W("defaults: {grace: 1m}\n", "")` | `UnknownField` at(3, 12), field `grace`, allowed `timeout`, `retries` | K1 | A |
| 109 | `W("", "    retries: {tries: 3}\n")` | `UnknownField` at(6, 15), field `tries`, allowed `attempts`, `delay`, `backoff` | K1 | A |
| 110 | `W("", "    check: {file: a, schema: b, mode: x}\n")` | `UnknownField` at(6, 33), field `mode`, allowed `file`, `schema` | K1 | A |
| 111 | `W("notify:\n  failed:\n    - run: x\n      id: y\n", "")` | `UnknownField` at(6, 7), field `id`, allowed `workdir`, `run`, `timeout`, `secrets` | K1 | A |
| 112 | `W("notify: {when: x}\n", "")` | `UnknownField` at(3, 10), field `when`, allowed `mode`, `failed`, `recovered` | K1, K2 | A |
| 113 | `W("params:\n  region:\n    type: string\n    required: true\n", "")` | `UnknownField` at(6, 5), field `required`, allowed `type`, `choices`, `default`, `description` | K1 | A |
| 114 | `W("version: 3\n", "")` | `UnknownField` at(3, 1), field `version`, allowed `{WF}` | K1 | A |
| 115 | `W("", "    when: x\n")` | `LaterField` at(6, 5), field `when`, feature `branching`; `line 6, column 5: the field when belongs to branching, which this version of Pero does not have` | K2, M1 | A |
| 116 | `W("schedule:\n  cron: \"0 3 * * *\"\n  catchup: true\n", "")` | `LaterField` at(5, 3), field `catchup`, feature `catch-up` | K2 | A |
| 117 | `W("run_after:\n  workflows: [a]\n", "")` | `LaterField` at(3, 1), field `run_after`; `line 3, column 1: the field run_after belongs to running after another workflow, which this version of Pero does not have` | K2 | A |
| 118 | `W("notify:\n  stalled:\n    - run: echo\n", "")` | `LaterField` at(4, 3), field `stalled`, feature `the stalled notification` | K2 | A |
| 119 | `W("when: x\n", "")`; `W("", "    catchup: true\n")`; `W("", "    When: x\n")` | `UnknownField`: at(3, 1), field `when`, allowed `{WF}`; at(6, 5), field `catchup`, allowed `{ST}`; at(6, 5), field `When`, allowed `{ST}` | K2 | A |
| 120 | `W("on_success:\n  - run: echo\n    when: x\n", "")` | `UnknownField` at(5, 5), field `when`, allowed `workdir`, `run`, `timeout`, `secrets` | K2 | A |
| 121 | `"format: 1\nsteps: []\n"` | `MissingField` at(1, 1), field `name`; `line 1, column 1: the field name is missing` | K3, M1 | A |
| 122 | `"format: 1\nname: w\nsteps:\n  - id: a\n"` | `MissingField` at(4, 5), field `run` | K3 | A |
| 123 | `W("schedule: {}\n", "")` | `MissingField` at(3, 11), field `cron` | K3 | A |
| 124 | `W("on_success:\n  - {}\n", "")`; `W("on_failure:\n  - timeout: 1m\n", "")`; `W("notify:\n  failed:\n    - workdir: x\n", "")` | `MissingField`, field `run`, at(4, 5); at(4, 5); at(5, 7) | K3 | A |
| 125 | `"format: 1\nname: w\nname: v\nsteps: []\n"`; `"format: 1\nname: w\n\"name\": v\nsteps: []\n"` | `DuplicateKey` at(3, 1), key `name`, each; `line 3, column 1: the key "name" is written twice` | K4, M1 | A |
| 126 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n    run: echo again\n"` | `DuplicateKey` at(6, 5), key `run` | K4 | A |
| 127 | `W("params:\n  a: {type: string, default: x}\n  a: {type: string, default: y}\n", "")` | `DuplicateKey` at(5, 3), key `a` | K4 | A |
| 128 | `W("1: x\n", "")`; `W("true: x\n", "")` | `UnknownField` at(3, 1), field `1`; field `true` | K5 | A |
| 129 | `W("~: x\n", "")`; `W("null: x\n", "")` | `InvalidValue` at(3, 1), `a text is expected here, and the value is empty or null` | K5 | A |
| 130 | `W("[a]: x\n", "")`; `W("{a: b}: x\n", "")` | `InvalidValue` at(3, 1), `a single value is expected here, not a list or a mapping` | K5 | A |

## 7. Values

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 131 | `"format: 1\nname: w\ndescription:\nschedule: ~\nconcurrency: null\nsteps:\n  - id: a\n    run: echo\n    timeout: ~\n    pool:\n    check:\n"` | Reads as `W("", "")` | V1 | A |
| 132 | `W("notify:\n", "")`; `W("defaults: NULL\n", "")`; `W("", "    workdir:\n    timeout:\n    retries:\n    grace: Null\n    pool:\n    probe:\n    check:\n    safe_to_restart:\n")`; `W("on_success:\n  - run: echo\n    workdir:\n    timeout:\n", "")` | The first three read as `W("", "")`; the fourth as `W("on_success:\n  - run: echo\n", "")` | V1 | A |
| 133 | `W("schedule:\n  cron: x\n  timezone:\n  enabled: ~\n", "")`; `W("concurrency:\n  max_runs: ~\n  on_overlap:\n", "")`; `W("defaults:\n  timeout:\n  retries:\n", "")`; `W("defaults:\n  retries:\n    attempts:\n    delay: ~\n    backoff: null\n", "")`; `W("notify:\n  mode:\n", "")`; `W("params:\n  a: {type: string, default: x, description: ~}\n", "")` | Each reads as the same file without the lines or the entry that hold a null: the block stays, as `schedule` with its `cron`, an empty `concurrency`, an empty `defaults`, a `retries` with nothing in it, an empty `notify`, and the parameter without a description | V1 | A |
| 134 | `"format: 1\nname: ~\nsteps: []\n"`; the same with `null`, `Null`, `NULL` | `InvalidValue` at(2, 7), `a text is expected here, and the value is empty or null` | V1 | A |
| 135 | `"format: 1\nname:\nsteps: []\n"`; `"format: 1\nname: w\nsteps:\n  - id: a\n    run:\n"`; `W("schedule:\n  cron:\n", "")`; `"format: 1\nname: w\nsteps:\n  - id:\n    run: echo\n"`; `W("", "    check:\n      file:\n      schema: s\n")` | `InvalidValue` with the message of case 134, at the colon: at(2, 5); at(5, 8); at(4, 7); at(4, 7); at(7, 11) | V1, M2 | A |
| 136 | `W("", "    needs: [~]\n")`; `W("", "    secrets: [null]\n")`; `W("vars: [~]\n", "")`; `W("params:\n  a: {type: choice, choices: [~], default: x}\n", "")`; `W("", "    needs:\n      -\n")` | `InvalidValue` with the message of case 134, at(6, 13); at(6, 15); at(3, 8); at(4, 31); at(7, 8) | V1, M2 | A |
| 137 | `"format: 1\nname: w\nsteps:\n"`; `W("", "    needs:\n")`; `W("", "    secrets: ~\n")`; `W("vars:\n", "")`; `W("on_success:\n", "")`; `W("always: null\n", "")`; `W("notify:\n  failed:\n", "")`; `W("on_success:\n  - run: echo\n    secrets:\n", "")` | `InvalidValue`, `a list is expected here`, at(3, 6); at(6, 10); at(6, 14); at(3, 5); at(3, 11); at(3, 9); at(4, 9); at(5, 12) | V1, V7 | A |
| 138 | `W("params:\n", "")`; `W("params:\n  a:\n", "")`; `"format: 1\nname: w\nsteps:\n  -\n"`; `W("on_success: [~]\n", "")` | `InvalidValue`, `a mapping is expected here`, at(3, 7); at(4, 4); at(4, 4); at(3, 14) | V1, V7 | A |
| 139 | `W("params:\n  a: {type: ~, default: x}\n", "")`; the same with `null`; `W("params:\n  a:\n    type:\n    default: x\n", "")` | `InvalidValue` at(4, 13), `"~" is not one of string, number, bool, choice`; at(4, 13), `"null" is not one of string, number, bool, choice`; at(5, 9), the first message | V1, V5 | A |
| 140 | `"format: 1\nname: \"null\"\ndescription: \"~\"\nsteps: []\n"`; `"format: 1\nname: w\ndescription: \"\"\nsteps: []\n"` | Read: the name is `null` and the description `~`; the description is the empty text, not absent | V1 | A |
| 141 | `"format: 1\nname: 123\ndescription: true\nsteps:\n  - id: 007\n    run: 1.50\n    workdir: 2026-12-25\n    probe: yes\n"` | Reads: the name `123`, the description `true`, the id `007`, the command `1.50`, the working directory `2026-12-25`, the probe `yes` | V2 | A |
| 142 | `W("schedule:\n  cron: x\n  enabled: {v}\n", "")` for v in `true`, `True`, `TRUE`; in `false`, `False`, `FALSE` | Reads with `enabled` true; false | V3 | A |
| 143 | The file of case 142 for v in `yes`, `no`, `on`, `off`, `y`, `n`, `Yes`, `tRuE`, `1`, `0` | `InvalidValue` at(5, 12), `true or false is expected here, not "{v}"` | V3 | A |
| 144 | The file of case 142 for v in `"true"`, `'false'`; `W("", "    safe_to_restart: \"true\"\n")` | `InvalidValue`, `true or false is expected here, written without quotes`, at(5, 12); at(5, 12); at(6, 22) | V3, M2 | A |
| 145 | The file of case 142 for v `[true]`; for v a vertical bar, followed by a line `    true` (a literal block) | `InvalidValue` at(5, 12), `a single value is expected here, not a list or a mapping`; at(6, 5), `true or false is expected here, not "true\n"` | V3, V7, M2 | A |
| 146 | `W("defaults:\n  retries:\n    attempts: {v}\n", "")` for v in `1`, `+3`, `0x10`, `0X10`, `0o17`, `0b11`, `4294967295` | Reads with `attempts` 1, 3, 16, 16, 15, 3, 4294967295 | V4 | A |
| 147 | The file of case 146 for v in `-1`, `1.0`, `1.5`, `1e2`, `010`, `00`, `1_000`, `4294967296`, `-0`, `abc`, `true` | `InvalidValue` at(5, 15), `a whole number is expected here, not "{v}"` | V4 | A |
| 148 | The file of case 146 for v in `"3"`, `'3'` | `InvalidValue` at(5, 15), `a whole number is expected here, written without quotes` | V4 | A |
| 149 | The file of case 146 for v in `0`, `+0`, `0x0`; `W("concurrency:\n  max_runs: 0\n", "")`; `W("defaults:\n  retries:\n    backoff: 0\n", "")`; `W("concurrency: {max_runs: 0}\n", "")` | `InvalidValue`, `a whole number from 1 is expected here, not 0`, at the key: at(5, 5) three times; at(4, 3); at(5, 5); at(3, 15) | V4, M2 | A |
| 150 | `W("concurrency:\n  max_runs: many\n", "")`; `W("concurrency:\n  max_runs: 0x10\n", "")`; `W("defaults:\n  retries:\n    backoff: 2.5\n", "")` | `InvalidValue` at(4, 13), `a whole number is expected here, not "many"`; reads with `max_runs` 16; `InvalidValue` at(5, 14), `… not "2.5"` | V4 | A |
| 151 | `W("concurrency:\n  on_overlap: {v}\n", "")` for v in `skip`, `queue`, `"queue"` | Reads with that word | V5 | A |
| 152 | The file of case 151 for v in `wait`, `Skip`, `SKIP`, `1`, `true` | `InvalidValue` at(4, 15), `"{v}" is not one of skip, queue` | V5 | A |
| 153 | The file of case 151 for v `[skip]`; `{skip: 1}`; `{wait: ~}` | `InvalidValue`: at(4, 15) and at(4, 22), `a single value is expected here, not a list or a mapping`; at(4, 16), `"wait" is not one of skip, queue` | V5, V7 | A |
| 154 | The file of case 151 for v `{skip: ~}`; `{skip: }` | Reads with `on_overlap` `skip` | V5 (A8) | A |
| 155 | `W("notify:\n  mode: merge\n", "")`; `W("params:\n  a: {type: text, default: x}\n", "")`; `W("params:\n  a: {type: boolean, default: x}\n", "")` | `InvalidValue` at(4, 9), `"merge" is not one of extend, replace`; at(4, 13), `"text" is not one of string, number, bool, choice`; at(4, 13), `"boolean" is not one of string, number, bool, choice` | V5 | A |
| 156 | `W("", "    timeout: 30\n")` | `InvalidValue` at(6, 14); `line 6, column 14: duration "30" is malformed: expected a whole number and a unit, such as 30s, 10m, 3h or 1d` | V6 | A |
| 157 | `"format: 1\nname: My Workflow\nsteps: []\n"` | `InvalidValue` at(2, 7); the message is the `Display` text of the error of `"My Workflow".parse::<WorkflowName>()`, which is `the workflow name "My Workflow" has the character 'M' at position 0: a name is made of a to z, 0 to 9, '-' and '_', and starts with a letter or a digit` | V6 | A |
| 158 | `W("", "    pool: A\n")`; `W("", "    needs: [A]\n")`; `W("", "    secrets: [a b]\n")`; `W("vars: [a-b]\n", "")`; `W("params:\n  A: {type: string, default: x}\n", "")`; `W("", "    grace: soon\n")`; `W("defaults:\n  retries:\n    delay: 1.5s\n", "")` | `InvalidValue` whose message is the `Display` text of the error of `text.parse::<T>()` for the offending text (`A`, `A`, `a b`, `a-b`, `A`, `soon`, `1.5s`) and the contract type T (`PoolName`, `StepId`, `SecretName`, `VarName`, `ParamName`, `Duration`, `Duration`), at(6, 11); at(6, 13); at(6, 15); at(3, 8); at(4, 3); at(6, 12); at(5, 12) | V6 | A |
| 159 | `W("", "    timeout: \"1m\"\n")`; `W("", "    timeout: 0s\n")` | Read with the timeout `1m`; `0s` | V6, section 1.1 | A |
| 160 | `"format: 1\nname: w\nsteps: none\n"`; `W("", "    needs: b\n")`; `W("vars: {a: b}\n", "")`; `W("on_failure: {run: echo}\n", "")`; `"format: 1\nname: w\nsteps:\n  a:\n    run: echo\n"` | `InvalidValue`, `a list is expected here`, at(3, 8); at(6, 12); at(3, 7); at(3, 13); at(4, 3) | V7 | A |
| 161 | `W("schedule: \"0 3 * * *\"\n", "")`; `W("params: [a]\n", "")`; `W("params:\n  a: string\n", "")`; `W("defaults: [a]\n", "")`; `W("", "    check: out.json\n")`; `W("", "    retries: 3\n")`; `W("notify: [a]\n", "")`; `"format: 1\nname: w\nsteps:\n  - echo\n"`; `W("on_failure:\n  - echo\n", "")` | `InvalidValue`, `a mapping is expected here`, at(3, 11); at(3, 9); at(4, 6); at(3, 11); at(6, 12); at(6, 14); at(3, 9); at(4, 5); at(4, 5) | V7 | A |
| 162 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: [echo, a]\n"`; `W("description: {a: b}\n", "")`; `W("", "    needs: [{a: b}]\n")`; `W("", "    workdir:\n      a: b\n")` | `InvalidValue`, `a single value is expected here, not a list or a mapping`, at(5, 10); at(3, 14); at(6, 13); at(7, 7) | V7 | A |
| 163 | `W("params:\n  a:\n    type: string\n    default: {v}\n", "")` for v in `true`, `True`, `FALSE` | Reads; the default is the boolean true, true, false | V8 | A |
| 164 | The file of case 163 for v in `3`, `-3`, `+1`, `0`, `0x10`, `0o17`, `0b11`, `18446744073709551615`, `-9223372036854775808` | Reads; the default is the whole number 3, −3, 1, 0, 16, 15, 3, 18446744073709551615, −9223372036854775808 | V8 | A |
| 165 | The file of case 163 for v in `0.5`, `1.50`, `1e3` | Reads; the default is the number 0.5, 1.5, 1000 with a fraction: its JSON form is `0.5`, `1.5`, `1000.0` | V8 | A |
| 166 | The file of case 163 for v in `yes`, `no`, `on`, `010`, `1_000`, `eu`, `2026-12-25`, `12:30`, `10m`, `NaN`, `inf`, `"3"`, `'true'`, `""` | Reads; the default is the text v, without its quotes | V8 | A |
| 167 | The file of case 163 for v in `.inf`, `-.inf`, `.nan`, `1e400` | `InvalidValue` at(6, 14), `the number "{v}" is not finite` | V8 | A |
| 168 | The file of case 163 for v `~`; nothing; `[a]`; `W("params:\n  a: {type: string, default: ~}\n", "")` | `InvalidValue` at the key: at(6, 5) with `expected a parameter value: a string, a number or a boolean, not null`, twice; at(6, 5) with `… not a list`; at(4, 21) with `… not null` | V8, M2 | A |
| 169 | The file of case 163 for v `{a: b}` | `InvalidValue` at(6, 14), `expected a parameter value: a string, a number or a boolean, not a mapping` | V8 | A |
| 170 | The file of case 163 for v in `18446744073709551616`, `-9223372036854775809` | `InvalidValue` at(6, 14), library text | V8 | A |
| 171 | `W("concurrency:\n  on_overlap: {skip: ~, queue: ~}\n", "")`; `W("concurrency:\n  on_overlap: {}\n", "")` | `InvalidValue` at(4, 25); at(4, 16); each message starts with `not valid here: ` and has more after it | V9 | A |
| 172 | `"format: 1\nname: w\nsteps: []\n"`; `"format: 1\nname: w\nsteps:\n  - {id: a, run: x}\n  - {id: a, run: y}\n"`; `W("", "    needs: [zzz, a, a]\n")`; `"format: 1\nname: w\nsteps:\n  - {id: a, run: \"\"}\n"`; `W("params:\n  a: {type: number, default: abc}\n", "")`; `W("params:\n  a: {type: string, choices: [x, x], default: y}\n", "")`; `W("schedule:\n  cron: not a cron\n  timezone: Mars/Olympus\n", "")` | All read: these are faults of 101 and 102 | Section 1.1, G4 | A |

## 8. Messages

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 173 | No file. `to_string()` of one value of each variant, built by hand with the place at(4, 5): `TooLarge { bytes: 300000 }`; `NotUtf8 { offset: 7 }`; `Empty`; `Syntax { message: "x y" }`; `SeveralDocuments`; `Anchor`; `Alias`; `Tag { tag: "!a" }`; `MergeKey`; `UnsupportedFormat { found: 0 }`; `UnsupportedFormat { found: 3 }`; `UnknownField { field: "f", allowed: ["a", "b"] }`; `LaterField { field: "when", feature: "branching" }`; `MissingField { field: "run" }`; `DuplicateKey { key: "k" }`; `InvalidValue { message: "x y" }` | The texts of M1, in this order: `the workflow file has 300000 bytes, and a workflow file has at most 262144`; `the workflow file is not UTF-8 text: the first byte that is not valid is at offset 7`; `the workflow file is empty: it has no fields`; `line 4, column 5: invalid YAML: x y`; `line 4, column 5: a second YAML document starts here, and a workflow file holds one`; `line 4, column 5: a value that starts with & must be in quotes: a workflow file has no anchors`; `line 4, column 5: a value that starts with * must be in quotes: a workflow file has no aliases`; `line 4, column 5: the tag "!a" is not allowed: a workflow file has no tags, and a value that starts with ! must be in quotes`; `line 4, column 5: the merge key << is not allowed: a workflow file has no merge keys`; `line 4, column 5: format version 0 is not valid: versions start at 1`; `line 4, column 5: format version 3 is newer than this version of Pero reads (up to 1)`; `line 4, column 5: unknown field "f": the fields here are a, b`; `line 4, column 5: the field when belongs to branching, which this version of Pero does not have`; `line 4, column 5: the field run is missing`; `line 4, column 5: the key "k" is written twice`; `line 4, column 5: x y` | M1 | A |
| 174 | No file. `place()` of the values of case 173 | `None` for the first three, `Some(at(4, 5))` for the others | M2 | A |
| 175 | No file. `Place { line: 4, column: 5 }.to_string()`; the order of `at(1, 9)`, `at(2, 1)` and `at(2, 3)` | `line 4, column 5`; they are in rising order | Section 5 | A |
| 176 | `"format: 1\nname: w\nsteps:\n  - {id: a, run: \"echo привет\", color: 1}\n"`; `"format: 1\nname: w\nsteps:\n  - {id: a, run: \"\u{1f600}\", color: 1}\n"` | `UnknownField` at(4, 33); at(4, 23): characters are counted, not bytes | M2 | A |
| 177 | `"format: 1\nname:\tMy W\nsteps: []\n"` | `InvalidValue` at(2, 7): a tab is one column | M2 | A |
| 178 | `"format: 1\nname: w\ndescription: \"привет\"\nsteps: []\nколір: 1\n"` | `UnknownField` at(5, 1), field `колір`; the text holds `unknown field "колір"` | M2, M3 | A |
| 179 | `"format: 1\nname: w\n"` + 120,000 lines `#` + `"color: 1\nsteps: []\n"` | `UnknownField` at(120003, 1) | M2 | A |
| 180 | `W(k + ": 1\n", "")` where k is 64 times `k`; 65 times; 900 times | `UnknownField` at(3, 1) with the whole key in `field`. The text has `unknown field "` + 64 times `k` + `"` followed by `: the fields` for 64, and by `...: the fields` for 65 and for 900 | M3 | A |
| 181 | `W("'" + k + "': 1\n", "")` where k is 400 times `ж`; 400 times U+2028; 400 times U+10FFFF; 400 times `\` | `UnknownField` at(3, 1). The quoted part of the text is `"` + 64 times `ж` + `"...`; `"` + 8 times `\u{2028}` + `"...`; `"` + 6 times `\u{10ffff}` + `"...`; `"` + 32 times `\\` + `"...` | M3, M4 | A |
| 182 | `W("\"my field\\n\": 1\n", "")`; `W("'say \"hi\"': 1\n", "")` | `UnknownField` at(3, 1) with the field `my field` and a line break; `say "hi"`. The texts hold `unknown field "my field\n":` with a backslash and an `n`, and `unknown field "say \"hi\"":` | M3 | A |
| 183 | `"format: 1\nname: "` + 3,000 times `A` + `"\nsteps: []\n"` | `InvalidValue` at(2, 7). The message has 303 characters: `the workflow name "`, 281 times `A`, `...`. The `Display` text has 321 | M3, M4 | A |
| 184 | `"format: 1\nname: \""` + 400 times `\x1b` + `"\"\nsteps: []\n"`, where `\x1b` is the four characters of the YAML escape | `InvalidValue` at(2, 7) with a message of 303 characters that ends with `...` | M3, M4 | A |
| 185 | `W("concurrency:\n  on_overlap: " + v + "\n", "")` where v is 3,000 times `w`; `W("", "    workdir: !" + t + " x\n")` where t is 500 times `t` | `InvalidValue` at(4, 15), `"` + 64 times `w` + `"... is not one of skip, queue`; `Tag` at(6, 14) with the whole tag in `tag`, and a text that holds `the tag "!` + 63 times `t` + `"... is not allowed` | M3 | A |

## 9. Bounds

Every file of this section has at most 262,144 bytes. `head` is `"format: 1\nname: w\nsteps: []\n"`. “Filled with u” means that u is repeated as long as the file stays within 262,144 bytes. No time is measured.

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 186 | `head` + `"description: "` filled with `[`; filled with `{`; `head` + `"x:\n"` filled with `- `; `head` filled with `? ` | `Syntax` each | L1, Y10 | A |
| 187 | `head` followed by lines, line k being k − 1 blanks and `a:`, as long as the file stays within the limit | `Syntax` at(259, 256) | L1, Y10 | A |
| 188 | `head` + 262,000 times `k` + `": 1\n"`; `head` + `"description: \""` + 262,000 times `k` | `Syntax` each | L1, Y2 | A |
| 189 | `head` + `"description: "` + 262,000 times `k` + `"\n"`; `head` filled with `"#\n"` | Read; the description of the first has 262,000 characters | L1 | A |
| 190 | `"format: 1\nname: w\nsteps:\n"` filled with `"- {id: a, run: b}\n"`; `"format: 1\nname: w\nsteps: ["` filled with `"{id: a,run: b},"` up to two bytes below the limit, + `"]\n"` | Read; the number of steps is the number of repeats | L1 | A |
| 191 | `head` + `"params:\n"` + the lines `"  p{i}: {type: string, default: x}\n"` for i from 0 to 6,999 | Reads with 7,000 parameters | L1 | A |
| 192 | `head` filled with `"---\n"` | `SeveralDocuments` at(4, 1) | L1, Y3 | A |
| 193 | `head` + `"a0: &a0 [x,x,x,x,x,x,x,x,x]\n"` + for i from 1 to 29 the line `"a{i}: &a{i} [*a{p},*a{p},*a{p},*a{p},*a{p},*a{p},*a{p},*a{p},*a{p}]\n"` with p = i − 1 | `Anchor` at(4, 5) | L1, Y4 | A |
| 194 | `"format: 1\nsteps: []\nname: "` + 262,000 times `A` + `"\n"` | `InvalidValue` at(3, 7) with a message of 303 characters | L1, M3 | A |

## 10. The skeleton

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 195 | The files `fail`, `env`, `ps` and `noop` of 020: `"format: 1\nname: {name}\nsteps:\n  - id: {step}\n    run: {run}\n    timeout: 1m\n"` with (`fail`, `boom`, `sh -c 'exit 3'`), (`env`, `show`, `env > env.txt`), (`ps`, `who`, `ps -o pgid= -p $$ > pgid.txt; echo $PPID > ppid.txt; ps -o args= -p $PPID > parent.txt`), (`noop`, `noop`, `"true"` in double quotes) | Read, with that name, id and command; the command of `noop` is `true` | S1 | A |
| 196 | The file `bad` of 020: `"format: 1\nname: bad\nsteps:\n  - id: hello\n    run: echo hello > hello.txt\n    timeout: 1m\ncolor: blue\n"` | `UnknownField` at(7, 1), field `color`, allowed `{WF}` | S1, K1 | A |
| 197 | `"format: 1\nname: notimeout\nsteps:\n  - id: a\n    run: \"true\"\n"` | Reads: a step without a timeout is 101’s fault | S1, section 1.1 | A |
| 198 | `scripts/check.sh` on the task branch | Green: the 43 tests of `tests/acceptance/tests/skeleton/` pass unchanged, `crates/pero` builds unchanged and its unit tests pass | S1, S2 | I |

## 11. Unit tests

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 199 | The function that turns an error of the library into a fault, given an error without a location and the place of the root at(2, 1) | The fault has the place at(2, 1) | M2 | U |
| 200 | The same function, given `DuplicateMappingKey` with no key | `DuplicateKey` with an empty `key` | K4, section 10 | U |
| 201 | The same function, given an `ExternalMessage` with a text of two lines that ends with a full stop | `Syntax` whose message is one line without the full stop | Y2, M3, M5 | U |
| 202 | Q on texts of 63, 64 and 65 letters; on 31 letters followed by 17 times `"`; on the empty text | The whole text in quotes for 63 and 64; 64 letters and `...` for 65; the 31 letters and 16 times `\"`, then `...`; `""` | M3 | U |
| 203 | C on texts of 299, 300 and 301 letters; on a text with a line break, a tab, U+001B and U+2028; on a text that ends with `..` | Unchanged for 299 and 300; 300 letters and `...` for 301; the four characters as `\n`, `\t`, `\u{1b}` and `\u{2028}`; without the two full stops | M3, M5 | U |
| 204 | The match over the errors of the library, one error of each variant of the table of section 10 | The fault that the table names | Section 10 | U |
| 205 | The unit test of 020, case 67 (`a_file_with_an_unknown_field_is_not_valid` or as it is named), which asserts the stub’s variant and text | Replaced by a test that `W("color: blue\n", "")` fails with `UnknownField` | Section 4 | U |

## Coverage

| Statement | Cases |
| --- | --- |
| G1 | 6, 7, 48 |
| G2 | 5 |
| G3 | 7 |
| G4 | 1 to 4, 172 |
| G5 | 8, 9 |
| O1 | 12, 17, 29, 30, 31, 62 |
| O2 | 32 to 35 |
| O3 | 36 to 47, 87 |
| O4 | 48 |
| E1 | 10 to 14 |
| E2 | 14 to 17 |
| E3 | 18 to 21 |
| E4 | 22 to 25 |
| E5 | 26 to 28 |
| Y1 | 49 |
| Y2 | 50 to 59, 85, 188 |
| Y3 | 60 to 62, 192 |
| Y4 | 63 to 65, 193 |
| Y5 | 35, 66 to 68 |
| Y6 | 69 to 71 |
| Y7 | 72, 73 |
| Y8 | 74 to 80 |
| Y9 | 81 to 83 |
| Y10 | 84 to 87, 186, 187 |
| F1 | 30, 78, 89, 99 to 101 |
| F2 | 88 to 90 |
| F3 | 91 to 95, 98 |
| F4 | 96 to 98 |
| F5 | 99, 102, 103 |
| K1 | 104 to 114, 196 |
| K2 | 4, 112, 115 to 120 |
| K3 | 44 to 47, 121 to 124 |
| K4 | 37, 102, 125 to 127, 200 |
| K5 | 128 to 130 |
| V1 | 2, 131 to 140 |
| V2 | 2, 141 |
| V3 | 77, 142 to 145 |
| V4 | 146 to 150 |
| V5 | 139, 151 to 155 |
| V6 | 43, 156 to 159 |
| V7 | 137, 138, 145, 153, 160 to 162 |
| V8 | 163 to 170 |
| V9 | 171 |
| M1 | 11, 15, 49, 60, 63, 66, 69, 81, 88, 96, 97, 104, 105, 115, 121, 125, 173 |
| M2 | 23, 24, 27, 80, 93, 94, 135, 136, 144, 145, 149, 168, 174, 176 to 179, 199 |
| M3 | 7, 178, 180 to 185, 194, 201 to 203, and the message rules in every case of kind A |
| M4 | 7, 181, 183, 184, and the message rules in every case of kind A |
| M5 | 7, 201, 203, and the message rules in every case of kind A |
| L1 | 186 to 194 |
| S1 | 1, 195 to 198 |
| S2 | 198 |
