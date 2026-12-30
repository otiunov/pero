# 101-workflow-validate: test cases

Design pass 1, iteration 1. The statements are those of `spec.md`, section 5.

Task 102-workflow-cron replaces case 163: its cases 177 to 196 in `tasks/102-workflow-cron/test-cases.md` take the place of it (`tasks/102-workflow-cron/spec.md`, section 5.10, X10). In this file only the wording of case 163 was corrected.

## Conventions

- The starting state of every case is one text, the file. Nothing else exists: no daemon, no clock, no folder, no environment, no network. Unless the case names another action, the action is `pero_workflow::validate(&w)`, where `w` is `pero_workflow::parse(file)`, which must be `Ok`; a case fails when it is not.
- Kind **A** is an acceptance test, in the new test binary `tests/acceptance/tests/workflow_validate/` (a `main.rs` and the modules the author likes), written from the specification and frozen. It needs no line in `tests/acceptance/Cargo.toml`, which already lists `pero-workflow`, `pero-contracts` and `serde_json`, and no change of `Cargo.lock`. No frozen file of another task changes. Kind **U** is a unit test inside `crates/pero-workflow`. Kind **C** is a check by reading or by a command. Kind **I** is checked by the integration step with `scripts/check.sh`.
- `HELLO`, `F(top, extra)`, `S(step)`, `G(items)`, `P(def)`, `MANY(n)`, `LIST(list, n)`, `FULL` and `ORDER` are those of the specification, section 6.1. Files are written as Rust string literals. `G` is written with its items in brackets: `G(a, b: a)` is `G` of the items `a` and `b: a`.
- Expected is the list of the faults by their `Display` texts, in order, one text per line of the cell; “none” is the empty list. The test compares the whole list of texts. Where a case gives values, it also compares them with `assert_eq!`. Where a case has several files or several values, their results are separated by a semicolon, in the order of the files, and each file has the one fault named for it.
- **The check of both functions.** For every file of every case of kind A that goes through `validate`, one helper also calls `check_bytes(file.as_bytes())` and checks F1 to F3: `hash` is `ContentHash::of` of the bytes; `result` is `Ok` of the workflow that `parse` gave when the list is empty, and `Err(FileError::Invalid(list))` otherwise; `findings()` is the `finding()` of every fault, in order, and every finding has the layer `CheckLayer::File`.
- **The message rules.** Every fault of every case of kind A is also checked by one helper against M2 to M6 and G4: the `Display` text has at most 400 characters, holds no control character and no U+2028 or U+2029, starts with a lower-case ASCII letter or a digit and does not end with a full stop; `message()` is that text when `step()` is `None`, and otherwise the text is the `Display` of the key, `: ` and `message()`; `finding()` has that `step`, that `message` and the layer `file`, and its `Display` text is the text of the fault; `std::error::Error::source` is `None`. The list of a case has at most 101 entries.
- **What a test must not do**, so that 102 and the contract tasks break no frozen file: no `match` on `ValidationError` without a `_` arm, no count of its variants, no `Workflow`, `Step` or `Hook` written as a struct literal, and no `schedule` block in a file whose list of faults is compared.
- Where a case says “`P` of” several definitions, each is the content of the Rust string literal that `P` takes, and the expected texts are in the same order.
- Short forms of the texts. `k` is the key as it is written, `fetch` or `on_failure.0`. `q` is a quoted value as it stands in the message: `"a\0"` is a quote, `a`, a backslash, `0` and a quote.

  | Short form | Text |
  | --- | --- |
  | NT(k) | `{k}: no timeout is set: set timeout here, or defaults.timeout for the whole workflow` |
  | ZT(k) | `{k}: timeout is 0s, and a timeout is at least 1s` |
  | ZD | `defaults.timeout is 0s, and a timeout is at least 1s` |
  | BR(k) | `{k}: run has no command: it is empty or holds only white space` |
  | BP(k) | `{k}: probe has no command: it is empty or holds only white space` |
  | NUL(k, f) | `{k}: {f} holds a NUL character (U+0000), which cannot be passed to the operating system` |
  | UN(k, n) | `{k}: needs names {n}, and the workflow has no step with that id` |
  | SN(k) | `{k}: needs names the step itself` |
  | DN(k, n) | `{k}: needs names the step {n} more than once` |
  | DS(k, n) | `{k}: secrets names the secret {n} more than once` |
  | DV(n) | `vars names the variable {n} more than once` |
  | ID(i, c) | `the step id {i} is used by {c} steps, and a step id is unique in a workflow` |
  | CY(n, chain) | `the steps need each other in a cycle of {n} steps: {chain} (each needs the next)` |
  | WT(found, type) | `the default of the parameter p is {found}, and its type is {type}`, followed by `: put the value in quotes to make it a text` when the type is `string` or `choice`, by `: a boolean is written true or false, without quotes` when it is `bool`, and by nothing when it is `number` |
  | NC(q) | `the default of the parameter p is the text {q}, which is not one of its choices` |
  | DC(q) | `the parameter p lists the choice {q} more than once` |
  | CN(type) | `the parameter p has choices, and its type is {type}: only a parameter of the type choice has choices` |
  | NOC | `the parameter p has the type choice and no choices` |
  | ND(q) | `the default of the parameter p is the text {q}, which holds a NUL character (U+0000) and cannot be passed to a step` |
  | NCH(q) | `the parameter p lists the choice {q}, which holds a NUL character (U+0000) and cannot be passed to a step` |
  | TMS(n) | `the workflow has {n} steps, and a workflow has at most 1000` |
  | TMC(l) | `{l} has 101 commands, and a list of commands has at most 100` |
  | TMF | `more than 100 faults were found, and only the first 100 are listed` |

## 1. General

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 1 | `HELLO` | none | G5, W1 to W7 | A |
| 2 | `FULL` | none | G5, T3, C5 | A |
| 3 | Each of: `F("", "")`; `G(a, b: a, c: a b, d: c)`; `G(b: a, a)`; `"format: 1\nname: w\ndefaults:\n  timeout: 10m\nsteps:\n  - id: a\n    run: echo\n"`; `F("concurrency: {}\nnotify: {}\ndefaults: {}\nvars: []\nparams: {}\non_success: []\n", "")`; `F("notify: {mode: replace}\n", "")`; `F("", "    grace: 0s\n    retries: {attempts: 2, delay: 0s, backoff: 1}\n")`; `F("", "    needs: []\n")`; `F("description: \"\"\n", "")`; `S("{id: a, run: echo, timeout: 1s}")`; `G(always, on_success: always)` | none for each | G5, N1 to N4, T3, section 5.5 | A |
| 4 | Each of: `F("", "    workdir: /etc\n")`; `F("", "    workdir: ../x\n")`; `F("", "    workdir: \"\"\n")`; `F("", "    check: {file: /etc/passwd, schema: ../s.json}\n")`; `F("", "    check: {file: \"\", schema: \" \"}\n")` | none for each: the shape of a path is not judged here | G5, section 5.5 | A |
| 5 | No file. `MAX_STEPS`, `MAX_LIST_COMMANDS`, `MAX_FAULTS` | `1_000`, `100`, `100`, each a `usize` | Section 4 | A |
| 6 | No file. A generic function with the bound `T: std::error::Error + std::fmt::Debug + Clone + PartialEq + Eq + Send + Sync + 'static` is called with `ValidationError` and with `FileError`; `TextField` is checked for `Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash + std::fmt::Display`; `FileCheck` for `Debug + Clone + PartialEq + Eq` | It compiles | G4 | A |
| 7 | No file. `std::error::Error::source` of every value of cases 140 to 149, of `FileError::Read(ParseError::Empty)` and of `FileError::Invalid` of one `NoSteps` | `None` for each | G4 | A |
| 8 | `validate` twice on the workflow of every file of the cases of kind A, and `check_bytes` twice on its bytes | The two results are equal | G1 | A |
| 9 | `check_bytes` of every start `D[..n]` of each of `HELLO`, `FULL`, `ORDER` and `F("", "")`, for n from 0 to its length in bytes | No panic. `hash` is `ContentHash::of` of the start. For `Ok(w)`: `findings()` is empty and `validate(&w)` is empty. For `Err(FileError::Read(e))`: `e` is the error of `parse_bytes` of the start, and `findings()` is one finding with the layer `file`, no step and the text of `e` as its message. For `Err(FileError::Invalid(list))`: the list is `validate` of the workflow that `parse_bytes` gives, it has from 1 to 101 faults that pass the message rules, and `findings()` has as many entries. How many starts fall into each group is not compared | G2, F1 to F3 | A |
| 10 | A `Workflow` built by hand with 1,000,000 steps `s0`, `s1`, …, each with `run: echo`, a timeout and a need of the step before it | One fault, `TooManySteps { count: 1_000_000 }`; no panic | G2, S2 | U |
| 11 | The functions of the validation, read | None calls itself, directly or through another; no closure does | G3 | C |

## 2. The list of steps

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 12 | `"format: 1\nname: w\nsteps: []\n"` | `the workflow has no steps`; the value is `NoSteps` | S1 | A |
| 13 | `"format: 1\nname: w\nsteps: []\non_success:\n  - run: \"\"\n"` | `the workflow has no steps`<br>BR(on_success.0)<br>NT(on_success.0) | S1, H1, O1, O2 | A |
| 14 | `MANY(1000)` | none | S2, W1 | A |
| 15 | `MANY(1001)` | TMS(1001); the value is `TooManySteps { count: 1001 }` | S2 | A |
| 16 | `MANY(1001)` with `"defaults: {timeout: 1m}\n"` removed and `"id: s7,"` replaced by `"id: s8,"`, followed by `"on_success:\n  - {run: x}\n"`: 1,001 steps without a timeout, two of them `s8`, and one hook command | TMS(1001)<br>NT(on_success.0) | S2 | A |
| 17 | `MANY(9000)`, 241,939 bytes | TMS(9000) | S2, L2 | A |
| 18 | `MANY(1000)` followed by `"on_success:\n"`, `"on_failure:\n"` and `"always:\n"`, each with 100 lines `"  - {run: x}\n"`, then `"notify:\n  failed:\n"` with 100 lines `"    - {run: x}\n"` and `"  recovered:\n"` with 100 such lines | none | W1, H1 | A |
| 19 | `G(a, a)` | ID(a, 2); the value is `DuplicateStepId { id: a, count: 2 }` | S3 | A |
| 20 | `G(a, b, a, b, a)` | ID(a, 3)<br>ID(b, 2) | S3 | A |
| 21 | `G(b, a, a, b)` | ID(b, 2)<br>ID(a, 2) | S3 | A |
| 22 | `G(a, a, b: a)` | ID(a, 2) | S3, S4, N3 | A |
| 23 | `G(a: b, a, b: a)` | ID(a, 2)<br>CY(2, `a -> b -> a`) | S4, Y1 | A |
| 24 | `G(a, a: a)` | ID(a, 2)<br>SN(a) | S4, N2 | A |
| 25 | `"format: 1\nname: w\nsteps:\n  - {id: a, run: echo}\n  - {id: a, run: \"\"}\n"` | ID(a, 2)<br>NT(a)<br>BR(a)<br>NT(a) | S4, O2, K1 | A |

## 3. Needs

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 26 | `F("", "    needs: [b]\n")` | UN(a, b); the value is `UnknownNeed { step: a, need: b }` | N3 | A |
| 27 | `F("", "    needs: [a]\n")` | SN(a); the value is `SelfNeed { step: a }` | N2 | A |
| 28 | `G(a, b: a a)` | DN(b, a); the value is `DuplicateNeed { step: b, need: a }` | N4 | A |
| 29 | `G(a, b: x y x x a a)` | UN(b, x)<br>UN(b, y)<br>DN(b, x)<br>DN(b, a) | N1 to N4, K1 | A |
| 30 | `G(a: a a)` | SN(a)<br>DN(a, a) | N2, N4 | A |
| 31 | `G(a: z y x)` | UN(a, z)<br>UN(a, y)<br>UN(a, x) | N3, K1 | A |
| 32 | `G(a, b, c: a b a b)` | DN(c, a)<br>DN(c, b) | N4 | A |
| 33 | `G(a: on_failure)` | UN(a, on_failure) | N3 | A |
| 34 | `F("", "    needs: [b" + ", b" × 87354 + "]\n")`: 262,142 bytes, 87,355 entries | UN(a, b)<br>DN(a, b) | N1, N3, N4, L2 | A |

## 4. Cycles

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 35 | `G(a: b, b: a)` | CY(2, `a -> b -> a`); the value is `Cycle { steps: [a, b] }` | Y1, Y2 | A |
| 36 | `G(a: c, b: a, c: b)` | CY(3, `a -> c -> b -> a`); the value is `Cycle { steps: [a, c, b] }` | Y2 | A |
| 37 | `G(c: a, b: c, a: b)` | CY(3, `c -> a -> b -> c`) | Y2, step 4 | A |
| 38 | `G(x: a, a: b, b: a)` | CY(2, `a -> b -> a`) | Y2, step 4 | A |
| 39 | `G(x: c, a: b, b: c, c: a)` | CY(3, `a -> b -> c -> a`): the walk meets the cycle at `c`, and the text starts with the step that stands first in the file | Y2, step 4 | A |
| 40 | `G(x: y, y: z, z: y)` | CY(2, `y -> z -> y`) | Y2 | A |
| 41 | `G(a: b, b: a, c: d, d: c)` | CY(2, `a -> b -> a`)<br>CY(2, `c -> d -> c`) | Y2, Y3 | A |
| 42 | `G(a: b, b: a c, c: b)` | CY(2, `a -> b -> a`): one fault, because `c` is free once `b` is | Y3, Y4 | A |
| 43 | `G(a: b c, b, c: a)` | CY(2, `a -> c -> a`): the walk passes the free step `b` | Y2, step 3 | A |
| 44 | `G(a: c b, b: a, c: a)` | CY(2, `a -> c -> a`): one fault, the first edge decides | Y2, step 3, Y4 | A |
| 45 | `G(a: b, b: c, c: d, d: a)` | CY(4, `a -> b -> c -> ... -> a`); the value is `Cycle { steps: [a, b, c, d] }` | Y2, M1 | A |
| 46 | `G(a: b, b: c, c: d, d: e, e: a)` | CY(5, `a -> b -> c -> ... -> a`) | M1 | A |
| 47 | `G(a: a b zz, b: a)` | CY(2, `a -> b -> a`)<br>SN(a)<br>UN(a, zz) | Y1, O1, O2 | A |
| 48 | `G(a, b: a c, c: b, d: c)` | CY(2, `b -> c -> b`) | Y2, step 1 | A |
| 49 | `G(a: b, b: a, c: a d, d: c, e: c f, f: e)` | CY(2, `a -> b -> a`)<br>CY(2, `c -> d -> c`)<br>CY(2, `e -> f -> e`) | Y2, step 5, Y3 | A |
| 50 | `G(a: b c, b: a, c: d, d: c)` | CY(2, `a -> b -> a`)<br>CY(2, `c -> d -> c`) | Y2, step 5 | A |
| 51 | `G(t: a c, a: b, b: a, c: d, d: c)` | CY(2, `a -> b -> a`)<br>CY(2, `c -> d -> c`) | Y2, Y3 | A |
| 52 | `G` of the 1,000 items `s{i}: s{(i + 1) mod 1000}`, i from 0 to 999 | CY(1000, `s0 -> s1 -> s2 -> ... -> s0`); `steps` holds `s0` to `s999` in this order | Y2, G3, L2 | A |
| 53 | `G` of the items `s{i}: s{i − 1}` for i from 999 down to 1, then `s0` | none | Y2, step 1, G3 | A |
| 54 | With A, B, C and D the letters `a`, `b`, `c` and `d` 64 times each: `G(A: B, B: C, C: A)` and `G(A: B, B: C, C: D, D: A)` | One `Cycle` each. The first text has 339 characters and holds the four ids A, B, C, A. The second has 346 characters and is `the steps need each other in a cycle of 4 steps: ` A ` -> ` B ` -> ` C ` -> ... -> ` A ` (each needs the next)` | M1, M4 | A |
| 55 | A `Workflow` built by hand with 1,000 steps of which each needs every other | No panic; at most 101 faults; the first is CY(2, `s0 -> s1 -> s0`) and the last of the 101 is `TooManyFaults` | Y2, O4, L2 | U |

## 5. Blank commands

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 56 | `S("{id: a, run: \"\", timeout: 1m}")` | BR(a); the value is `BlankRun { step: StepKey::Step(a) }` | C1 | A |
| 57 | `S("{id: a, run: \"  \", timeout: 1m}")` | BR(a) | C1 | A |
| 58 | `S("{id: a, run: \"\\t\\n\", timeout: 1m}")` | BR(a) | C1 | A |
| 59 | `S("{id: a, run: \"\\u00a0\", timeout: 1m}")`: a no-break space | BR(a) | C1 | A |
| 60 | `"format: 1\nname: w\nsteps:\n  - id: a\n    timeout: 1m\n    run: \|\n\n"`: an empty block scalar | BR(a) | C1 | A |
| 61 | `S("{id: a, run: \"\\u200b\", timeout: 1m}")`: a zero width space, which is not white space | none | C1 | A |
| 62 | `S("{id: a, run: \"# nothing\", timeout: 1m}")` | none | C1 | A |
| 63 | `"format: 1\nname: w\nsteps:\n  - id: a\n    timeout: 1m\n    run: \|\n      set -e\n      uv run a.py\n"` | none | C1, C4 | A |
| 64 | `F("on_success:\n  - {run: \"\", timeout: 1m}\n", "")` | BR(on_success.0); the value is `BlankRun { step: StepKey::Entry { list: CommandList::OnSuccess, index: 0 } }` | C1, H1 | A |
| 65 | `F("", "    probe: \"\"\n")` | BP(a); the value is `BlankProbe { step: a }` | C2 | A |
| 66 | `F("", "    probe: \"   \"\n")` | BP(a) | C2 | A |

In cases 60 and 63 the vertical bar is the block scalar sign of YAML; the backslash before it belongs to the table and not to the file.

## 6. Timeouts

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 67 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n"` | NT(a); the value is `MissingTimeout { step: StepKey::Step(a) }` | T1 | A |
| 68 | `"format: 1\nname: w\ndefaults: {}\nsteps:\n  - id: a\n    run: echo\n"` | NT(a) | T1 | A |
| 69 | `"format: 1\nname: w\ndefaults: {retries: {attempts: 2}}\nsteps:\n  - id: a\n    run: echo\n"` | NT(a) | T1 | A |
| 70 | `S("{id: a, run: echo, timeout: 0s}")`, and the same with `0m`, `0h` and `0d` | ZT(a) for each; the value is `ZeroTimeout { step: StepKey::Step(a) }` | T2 | A |
| 71 | `"format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo}\n"` | ZD; the value is `ZeroDefaultTimeout` | Z1, T3 | A |
| 72 | `"format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo, timeout: 1m}\n"` | ZD | Z1 | A |
| 73 | `"format: 1\nname: w\ndefaults: {timeout: 0s}\nsteps:\n  - {id: a, run: echo, timeout: 0s}\n"` | ZD<br>ZT(a) | Z1, T2, O1, O2 | A |
| 74 | `"format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n  - {id: a, run: echo, timeout: 0s}\n"` | ZT(a) | T2 | A |
| 75 | `F("on_failure:\n  - run: x\n", "")` | NT(on_failure.0) | T1, H1 | A |
| 76 | `"format: 1\nname: w\ndefaults: {timeout: 5m}\nsteps:\n  - {id: a, run: echo}\non_failure:\n  - run: x\nnotify:\n  failed:\n    - run: y\n"` | none | T3, W5 | A |
| 77 | `F("always:\n  - {run: x, timeout: 0s}\n", "")` | ZT(always.0) | T2, H1 | A |
| 78 | `F("notify:\n  failed:\n    - run: x\n  recovered:\n    - {run: y, timeout: 0s}\n", "")` | NT(notify_failed.0)<br>ZT(notify_recovered.0) | T1, T2, H1 | A |
| 79 | `"format: 1\nname: w\nsteps:\n  - {id: a, run: echo}\n  - {id: b, run: echo, timeout: 1m}\n  - {id: c, run: echo}\n"` | NT(a)<br>NT(c) | T1, O2 | A |
| 80 | `S("{id: a, run: echo, timeout: ~}")`: what the reader does with a null is an open decision of the person (100, section 11), so the case is not frozen | NT(a), as long as the reader reads a null as absent | T1 | U |

## 7. The NUL character

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 81 | `"format: 1\nname: w\nsteps:\n  - id: a\n    run: \"a\\0b\"\n    timeout: 1m\n"` | NUL(a, run); the value is `NulCharacter { step: StepKey::Step(a), field: TextField::Run }` | C3 | A |
| 82 | `F("", "    probe: \"\\0\"\n")` | NUL(a, probe) | C3 | A |
| 83 | `F("", "    workdir: \"x\\0\"\n")` | NUL(a, workdir) | C3 | A |
| 84 | `F("", "    check: {file: \"r\\0.json\", schema: \"s.json\\0\"}\n")` | NUL(a, check.file)<br>NUL(a, check.schema) | C3, K1 | A |
| 85 | `F("", "    workdir: \"a\\x00\"\n    probe: \"ab\\u0000\"\n")` | NUL(a, workdir)<br>NUL(a, probe) | C3 | A |
| 86 | `"format: 1\nname: w\nsteps:\n  - id: a\n    workdir: \"\\0\"\n    run: \"\\0\"\n    timeout: 1m\n    probe: \"\\0\"\n    check: {file: \"\\0\", schema: \"\\0\"}\n"` | NUL(a, workdir)<br>NUL(a, run)<br>NUL(a, probe)<br>NUL(a, check.file)<br>NUL(a, check.schema): a text that is only a NUL is not blank | C3, C1, C2, K1 | A |
| 87 | `F("", "    probe: \" \\0\"\n")` | NUL(a, probe) | C3, C2 | A |
| 88 | `F("on_success:\n  - {run: \"x\\0\", workdir: \"\\0\", timeout: 1m}\n", "")` | NUL(on_success.0, workdir)<br>NUL(on_success.0, run) | C3, K2 | A |
| 89 | `F("notify:\n  failed:\n    - {run: \"\\0\", timeout: 1m}\n", "")` | NUL(notify_failed.0, run); the value is `NulCharacter { step: StepKey::Entry { list: CommandList::NotifyFailed, index: 0 }, field: TextField::Run }` | C3, H1 | A |
| 90 | `F("", "    probe: \"printf '\\e[0m\\a'\"\n    workdir: \"a\\tb\\nc\"\n    check: {file: \"\\x7f\", schema: \"\\x01\"}\n")` | none | C4 | A |
| 91 | `F("description: \"a\\0b\"\nparams:\n  p: {type: string, default: x, description: \"\\0\"}\n", "")` | none | C4, G5 | A |
| 92 | `P("{type: string, default: \"line 1\\nline 2\\e\"}")` | none | P4, C4 | A |

## 8. Secrets and variables

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 93 | `F("", "    secrets: [A, A]\n")` | DS(a, A); the value is `DuplicateSecret { step: StepKey::Step(a), name: A }` | C5 | A |
| 94 | `F("", "    secrets: [A, B, A, A, B]\n")` | DS(a, A)<br>DS(a, B) | C5 | A |
| 95 | `F("on_success:\n  - {run: x, timeout: 1m, secrets: [S, S]}\n", "")` | DS(on_success.0, S) | C5, H1 | A |
| 96 | `"format: 1\nname: w\ndefaults: {timeout: 1m}\nsteps:\n  - {id: a, run: echo, secrets: [A]}\n  - {id: b, run: echo, secrets: [A]}\non_success:\n  - {run: echo, secrets: [A]}\n"` | none | C5 | A |
| 97 | `F("vars: [A, A]\n", "")` | DV(A); the value is `DuplicateVar { name: A }` | V1 | A |
| 98 | `F("vars: [B, A, B, A, B]\n", "")` | DV(B)<br>DV(A) | V1 | A |

## 9. Parameters

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 99 | `P("{type: bool, default: eu}")` | WT(`the text "eu"`, bool); the value is `DefaultWrongType { param: p, expected: ParamType::Bool, default: ParamValue::String("eu") }` | P5 | A |
| 100 | `P` of `{type: bool, default: yes}`; `{type: bool, default: 1}`; `{type: bool, default: \"true\"}` | WT(`the text "yes"`, bool); WT(`the number 1`, bool); WT(`the text "true"`, bool) | P5, M1 | A |
| 101 | `P` of `{type: string, default: 3}`; `{type: string, default: true}`; `{type: string, default: 1.50}`; `{type: string, default: 0x1F}`; `{type: string, default: -7}`; `{type: string, default: 3.0}`; `{type: string, default: 18446744073709551615}` | WT(`the number 3`, string); WT(`the boolean true`, string); WT(`the number 1.5`, string); WT(`the number 31`, string); WT(`the number -7`, string); WT(`the number 3.0`, string); WT(`the number 18446744073709551615`, string) | P5, M1 | A |
| 102 | `P` of `{type: number, default: \"3\"}`; `{type: number, default: 010}`; `{type: number, default: 1_000}`; `{type: number, default: true}` | WT(`the text "3"`, number); WT(`the text "010"`, number); WT(`the text "1_000"`, number); WT(`the boolean true`, number) | P5, M1 | A |
| 103 | `P` of `{type: choice, choices: [1, 2], default: 1}`; `{type: choice, choices: [true, false], default: true}` | WT(`the number 1`, choice); WT(`the boolean true`, choice) | P5 | A |
| 104 | `P("{type: choice, choices: [a, b], default: c}")` | NC(`"c"`); the value is `DefaultNotAChoice { param: p, default: "c" }` | P6 | A |
| 105 | `P("{type: choice, default: a}")` and `P("{type: choice, choices: [], default: a}")` | NOC for each; the value is `NoChoices { param: p }` | P2, P6 | A |
| 106 | `P("{type: choice, default: 1}")` | NOC<br>WT(`the number 1`, choice) | P2, P5 | A |
| 107 | `P` of `{type: string, choices: [a], default: a}`; `{type: bool, choices: [true], default: true}` | CN(string); CN(bool). The first value is `ChoicesNotAllowed { param: p, kind: ParamType::String }` | P1 | A |
| 108 | `P("{type: number, choices: [a, a], default: x}")` | CN(number)<br>WT(`the text "x"`, number): the two equal choices are not reported | P1, P3, P5 | A |
| 109 | `P("{type: choice, choices: [a, a], default: b}")` | DC(`"a"`)<br>NC(`"b"`); the first value is `DuplicateChoice { param: p, choice: "a" }` | P3, P6 | A |
| 110 | `P("{type: choice, choices: [a, b, a, a, b], default: a}")` | DC(`"a"`)<br>DC(`"b"`) | P3 | A |
| 111 | `P("{type: choice, choices: [a, A, \" a\"], default: A}")` | none | P3, P6 | A |
| 112 | `F("params:\n  a: {type: number, default: 0.5}\n  b: {type: number, default: -3}\n  c: {type: number, default: 0x1F}\n  d: {type: bool, default: True}\n  e: {type: string, default: \"2026\"}\n  f: {type: string, default: \"\"}\n  g: {type: choice, choices: [eu, us], default: eu}\n  h: {type: number, default: 1e3}\n  i: {type: choice, choices: [\"\"], default: \"\"}\n", "")` | none | P1 to P6, W7 | A |
| 113 | `F("params:\n  b: {type: bool, default: x}\n  a: {type: bool, default: y}\n  a_1: {type: bool, default: z}\n  a0: {type: bool, default: q}\n", "")` | Four faults `the default of the parameter {n} is the text "{v}", and its type is bool: a boolean is written true or false, without quotes`, with (n, v) in this order: (a, y), (a0, q), (a_1, z), (b, x) | O1 | A |
| 114 | `P("{type: number, default: \"" + "k" × 100 + "\"}")` | WT(`the text "` + `k` × 64 + `"...`, number); the field `default` of the value holds all 100 letters | M1, M3 | A |
| 115 | `P("{type: number, default: \"say \\\"hi\\\"\\n\\\\\"}")`: the default is `say "hi"`, a line break and a backslash | `the default of the parameter p is the text "say \"hi\"\n\\", and its type is number`, where `\"`, `\n` and `\\` are two characters each | M1, M5 | A |
| 116 | `P("{type: number, default: \"a\\u2028b\\u0085c\\td\\x7fe\\u2029\"}")`: the default holds U+2028, U+0085, a tab, U+007F and U+2029 | `the default of the parameter p is the text "a\u{2028}b\u{85}c\td\u{7f}e\u{2029}", and its type is number`, every backslash written as a character | M1, M5 | A |
| 117 | With c the letter `c` 70 times: `P("{type: choice, choices: [" + c + ", " + c + "], default: " + c + "}")` | DC(`"` + `c` × 64 + `"...`) | M1, M3 | A |
| 118 | `P("{type: choice, choices: [a], default: \"" + "é" × 65 + "\"}")` | NC(`"` + `é` × 64 + `"...`) | M1, M3 | A |
| 119 | With N the letter `p` 64 times as the name of the parameter in place of `p`, and the default `"` 40 times, written `\"` in the file: `F("params:\n  " + N + ": {type: bool, default: \"" + "\\\"" × 40 + "\"}\n", "")` | `the default of the parameter ` N ` is the text "` + `\"` × 32 + `"..., and its type is bool: a boolean is written true or false, without quotes`: 32 quotes, each behind a backslash | M1, M3, M4 | A |

### 9.1 The NUL character in a parameter

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 120 | `P("{type: string, default: \"a\\0\"}")` | ND(`"a\0"`); the value is `NulInDefault { param: p, default: "a\0" }`, where the default is the two characters `a` and NUL | P4 | A |
| 121 | `P("{type: number, default: \"\\0\"}")` | ND(`"\0"`)<br>WT(`the text "\0"`, number) | P4, P5 | A |
| 122 | `P("{type: choice, choices: [a, \"b\\0c\", \"b\\0c\", \"\\0\"], default: a}")` | NCH(`"b\0c"`)<br>DC(`"b\0c"`)<br>NCH(`"\0"`); the first value is `NulInChoice { param: p, choice: "b\0c" }` with a NUL as its second character | P3 | A |
| 123 | `P("{type: choice, choices: [\"\\0\"], default: \"\\0\"}")` | NCH(`"\0"`)<br>ND(`"\0"`) | P3, P4, P6 | A |
| 124 | `P("{type: string, choices: [\"\\0\"], default: a}")` | CN(string) | P1, P3 | A |
| 125 | `P("{type: choice, choices: [a], default: \"\\0\"}")` | ND(`"\0"`)<br>NC(`"\0"`) | P4, P6 | A |
| 126 | `P("{type: choice, choices: [\"" + "c" × 70 + "\\0\"], default: a}")` | NCH(`"` + `c` × 64 + `"...`)<br>NC(`"a"`): the cut hides the NUL, and the message still names it | P3, M3 | A |

## 10. The five lists

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 127 | `"format: 1\nname: w\nsteps:\n  - {id: a, run: echo, timeout: 1m}\non_success:\n  - {run: x}\non_failure:\n  - {run: x, timeout: 1m}\n  - {run: x}\nalways:\n  - {run: x}\nnotify:\n  failed:\n    - {run: x}\n  recovered:\n    - {run: x, timeout: 1m}\n    - {run: x, timeout: 1m}\n    - {run: x}\n"` | NT(on_success.0)<br>NT(on_failure.1)<br>NT(always.0)<br>NT(notify_failed.0)<br>NT(notify_recovered.2) | H1, O2 | A |
| 128 | `LIST(l, 101)` for each l of `on_success`, `on_failure`, `always`, `notify.failed`, `notify.recovered` | One fault each: TMC(l), with l as written here. The values are `TooManyCommands { list, count: 101 }` with `CommandList::OnSuccess`, `OnFailure`, `Always`, `NotifyFailed`, `NotifyRecovered` | H1, M1 | A |
| 129 | `LIST(on_success, 100)` | The 100 faults NT(on_success.0) to NT(on_success.99), in the order of the positions; no `TooManyFaults` | H1, O3 | A |
| 130 | `LIST(on_success, 3)` | NT(on_success.0)<br>NT(on_success.1)<br>NT(on_success.2) | H1, O2 | A |

## 11. Order and the cut

`UNK(n)` is the line `"    needs: [x0, x1, …]\n"` with the n entries `x0` to `x{n−1}`, joined by a comma and a blank. `VARS(n)` is the line `"vars: [V0, V0, V1, V1, …]\n"` with every name `V0` to `V{n−1}` twice.

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 131 | `ORDER` | The 28 texts of the specification, section 6.2, in that order | O1, O2, K1, K2, T3, S4 | A |
| 132 | `F("", UNK(100))` | The 100 faults UN(a, x0) to UN(a, x99) | O3 | A |
| 133 | `F("", UNK(101))` | 101 entries: TMF, then UN(a, x0) to UN(a, x99). The first value is `TooManyFaults` | O4 | A |
| 134 | `F("vars: [A, A]\n", UNK(99))` | 100 entries: DV(A), then UN(a, x0) to UN(a, x98) | O3 | A |
| 135 | `F("vars: [A, A]\n", UNK(100))` | 101 entries: DV(A), TMF, then UN(a, x0) to UN(a, x98) | O4 | A |
| 136 | `F(VARS(100), "")` | The 100 faults DV(V0) to DV(V99) | O3 | A |
| 137 | `F(VARS(100), UNK(1))` | 101 entries: DV(V0) to DV(V99), then TMF | O4 | A |
| 138 | `F(VARS(150), UNK(5))` | 101 entries: DV(V0) to DV(V99), then TMF | O4 | A |
| 139 | `F(VARS(60), UNK(60))` | 101 entries: DV(V0) to DV(V59), TMF, then UN(a, x0) to UN(a, x39) | O4 | A |

## 12. The texts of the values

The values are built by hand. `a`, `b`, `c`, `d` and `fetch` are step ids, `p` is a parameter name. For each value the case compares `to_string()` with the text, `message()` with the text without the key and the two characters after it, and `step()` with the key, which is `None` where the text starts with no key.

| # | Value | `Display` text | Statement | Kind |
| --- | --- | --- | --- | --- |
| 140 | `DuplicateVar { name: A }` | DV(A) | M1, M2 | A |
| 141 | `ChoicesNotAllowed { param: p, kind: ParamType::Bool }`; `NoChoices { param: p }` | CN(bool); NOC | M1 | A |
| 142 | `NulInChoice { param: p, choice: "b\0c" }`; `DuplicateChoice { param: p, choice: "eu" }`; `NulInDefault { param: p, default: "a\0" }`; `DefaultNotAChoice { param: p, default: "us" }`, where `\0` is a NUL | NCH(`"b\0c"`); DC(`"eu"`); ND(`"a\0"`); NC(`"us"`) | M1 | A |
| 143 | `DefaultWrongType { param: p, expected, default }` with (`ParamType::String`, the number 3), (`ParamType::Bool`, the text `yes`), (`ParamType::Number`, the boolean `false`), (`ParamType::Choice`, the boolean `true`) | WT(`the number 3`, string); WT(`the text "yes"`, bool); WT(`the boolean false`, number); WT(`the boolean true`, choice) | M1 | A |
| 144 | `ZeroDefaultTimeout`; `NoSteps`; `TooManySteps { count: 1001 }`; `DuplicateStepId { id: a, count: 2 }`; `TooManyFaults` | ZD; `the workflow has no steps`; TMS(1001); ID(a, 2); TMF | M1 | A |
| 145 | `Cycle { steps }` with `[a, b]`, `[a, c, b]` and `[a, b, c, d]` | CY(2, `a -> b -> a`); CY(3, `a -> c -> b -> a`); CY(4, `a -> b -> c -> ... -> a`) | M1 | A |
| 146 | `TooManyCommands { list, count: 101 }` for the five lists | TMC(on_success); TMC(on_failure); TMC(always); TMC(notify.failed); TMC(notify.recovered) | M1 | A |
| 147 | `SelfNeed { step: a }`; `UnknownNeed { step: a, need: b }`; `DuplicateNeed { step: b, need: a }`; `BlankProbe { step: a }` | SN(a); UN(a, b); DN(b, a); BP(a). `step()` is `StepKey::Step` of the field `step` | M1, M2 | A |
| 148 | `NulCharacter { step: StepKey::Step(a), field }` for the five fields, and `NulCharacter { step: StepKey::Entry { list: CommandList::Always, index: 2 }, field: TextField::Run }` | NUL(a, workdir); NUL(a, run); NUL(a, probe); NUL(a, check.file); NUL(a, check.schema); NUL(always.2, run) | M1, M2 | A |
| 149 | `BlankRun { step: StepKey::Entry { list: CommandList::NotifyRecovered, index: 10 } }`; `MissingTimeout { step: StepKey::Step(fetch) }`; `ZeroTimeout { step: StepKey::Entry { list: CommandList::OnFailure, index: 0 } }`; `DuplicateSecret { step: StepKey::Step(a), name: TOKEN }` | BR(notify_recovered.10); NT(fetch); ZT(on_failure.0); DS(a, TOKEN) | M1, M2 | A |
| 150 | `TextField::Workdir`, `Run`, `Probe`, `CheckFile`, `CheckSchema`: `as_str()` and the `Display` text | `workdir`, `run`, `probe`, `check.file`, `check.schema`, the same for both | Section 4 | A |
| 151 | `NulInDefault { param: N, default: D }` with N the letter `p` 64 times and D the character `"` 10,000 times; `Cycle { steps: [] }` | The first text has at most 400 characters and passes the message rules. The second is `the steps need each other in a cycle of 0 steps:  (each needs the next)`, with two blanks after the colon | M4, M1 | U |

## 13. The file check

| # | File and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 152 | `check_bytes(HELLO)` | `hash.to_string()` is `sha256:302c93dac5d8c33a7541589b049765967c7cf9e512d03856478ee77fcd144322`; `result` is `Ok` and equal to `parse(HELLO)`; `findings()` is empty | F1, F2, F3 | A |
| 153 | `check_bytes` of `F("color: blue\n", "")` | `hash.to_string()` is `sha256:88a8cddb65110aa95157e2bdfce47250048acc4b1e67056abdc75c8c14e347f9`. `result` is `Err(FileError::Read(e))` with `e` the error of `parse_bytes` of the same bytes, a `ParseError::UnknownField`. The `Display` text of the `FileError` is the text of `e`. `findings()` is one finding: the layer `file`, no step, the text of `e` as its message, which starts with `line 3, column 1: unknown field "color"`. As JSON it has the members `layer` and `message` and no `step` | F1 to F5 | A |
| 154 | `check_bytes` of `"format: 1\nname: w\nsteps:\n  - id: a\n    run: echo\n    needs: [b]\n"` | `hash.to_string()` is `sha256:1c9e44017301c5bef8b5bca074825eb0db598117ff8214114fe4056f4ec66a6a`. `result` is `Err(FileError::Invalid(vec![UnknownNeed { step: a, need: b }, MissingTimeout { step: StepKey::Step(a) }]))`. The `Display` text of the error is `fault 1 of 2: a: needs names b, and the workflow has no step with that id`. `findings()`, written with `serde_json::to_string`, is `{"layer":"file","step":"a","message":"needs names b, and the workflow has no step with that id"}` and `{"layer":"file","step":"a","message":"no timeout is set: set timeout here, or defaults.timeout for the whole workflow"}` | F1 to F5 | A |
| 155 | `check_bytes(b"")` | `hash.to_string()` is `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`; `result` is `Err(FileError::Read(ParseError::Empty))`; one finding | F1, F2, F3 | A |
| 156 | `check_bytes(&[0xff])` | `hash` is `ContentHash::of(&[0xff])`; `result` is `Err(FileError::Read(e))` with `e` the error of `parse_bytes(&[0xff])`; one finding without a step | F1, F2, F3 | A |
| 157 | `check_bytes` of the bytes `EF BB BF` followed by `HELLO` | `hash.to_string()` is `sha256:d6a4ac7d275ee390fd0545e24f408cbf10a89a1bc21e8255b3c80e13237c7ee9`, which is not the hash of case 152; `result` is `Ok` and equal to the `result` of case 152 | F1 | A |
| 158 | `check_bytes` of `MAX_WORKFLOW_BYTES` + 1 bytes `#` | `hash` is `ContentHash::of` of these bytes; `result` is `Err(FileError::Read(ParseError::TooLarge { bytes: 262_145 }))` | F1, F2 | A |
| 159 | `check_bytes` of `"format: 1\nname: w\nsteps: []\ncolor: blue\n"`: a file with a fault of reading and a fault that validation would find | `result` is `Err(FileError::Read(_))`, and `findings()` has one entry: nothing is validated | F2, F3 | A |
| 160 | `FileError::from(ParseError::Empty)` | `FileError::Read(ParseError::Empty)`; its `Display` text is the one of `ParseError::Empty` | F4, section 4 | A |
| 161 | `FileError::Invalid` of the 101 faults of case 133: its `Display` text, and `findings()` | `fault 1 of 101: more than 100 faults were found, and only the first 100 are listed`; 101 findings, the first without a step and the others with the step `a` | F3, F4 | A |
| 162 | `FileError::Invalid(vec![])`: its `Display` text and `findings()` | `an empty list of faults`; no finding | F4 | U |

## 14. The place of 102, and checks

| # | Start and action | Expected | Statement | Kind |
| --- | --- | --- | --- | --- |
| 163 | `F("schedule: {cron: not a cron, timezone: Nowhere/None}\n", "")`, and `FULL` with the `schedule` block of `EXAMPLE` of 011 | none, until 102 is merged; the developer of 102 replaces the case with case 196 of the test cases of 102 | X3, G5 | U |
| 164 | `F("description: x\nconcurrency: {max_runs: 5, on_overlap: queue}\nnotify: {mode: replace}\n", "    retries: {attempts: 9, delay: 1d, backoff: 9}\n    grace: 0s\n    pool: nope\n    safe_to_restart: true\n")` | none: none of these fields is judged | G5 | A |
| 165 | The diff of the task branch against main | It changes only `crates/pero-workflow/src/**`, `tasks/101-workflow-validate/**`, the section `## 101-workflow-validate` of `docs/open-questions.md` and new files under `tests/acceptance/tests/workflow_validate/`. No `Cargo.toml` and no `Cargo.lock` changes, and no file of another test binary | Sections 8 and 11 | C |
| 166 | `crates/pero-workflow/src/`, read | Q is the one function of 100 and is not copied; the key and the message of a fault are not built in two places; `lib.rs` describes validation and exports the names of section 4 | Sections 3 and 9 | C |
| 167 | The acceptance tests of the task, read | No `schedule` block in a file whose faults are compared; no `match` on `ValidationError` without a `_` arm; no struct literal of a contract workflow type | X3, section 7 | C |
| 168 | `scripts/check.sh` on the task branch | Green: the lints find no `unwrap`, `expect`, `panic` or print in the crate; the test binaries of 100 and of the skeleton pass unchanged; `crates/pero` builds unchanged | Section 1, G2 | I |

## Coverage

| Statement | Cases |
| --- | --- |
| G1 | 8 |
| G2 | 9, 10, 168 |
| G3 | 11, 52, 53 |
| G4 | 6, 7 |
| G5 | 1 to 4, 91, 163, 164 |
| V1 | 97, 98, 131 |
| P1 | 107, 108, 124 |
| P2 | 105, 106 |
| P3 | 109 to 111, 122 to 124, 126 |
| P4 | 92, 120, 121, 123, 125 |
| P5 | 99 to 103, 106, 108, 121 |
| P6 | 104, 105, 109, 111, 123, 125 |
| Z1 | 71 to 73, 131 |
| S1 | 12, 13 |
| S2 | 14 to 17, 10 |
| S3 | 19 to 22 |
| S4 | 22 to 25, 131 |
| N1 to N4 | 26 to 34 |
| Y1 to Y4 | 23, 35 to 55 |
| C1 | 56 to 64, 86 |
| C2 | 65, 66, 86, 87 |
| C3 | 81 to 89 |
| C4 | 63, 90 to 92 |
| C5 | 93 to 96 |
| T1 to T3 | 67 to 80 |
| H1 | 13, 18, 64, 75, 77, 78, 127 to 130 |
| K1, K2 | 25, 29, 84, 86, 88, 131 |
| O1 to O4 | 13, 47, 73, 113, 127, 131 to 139 |
| O5 | 34, 55 |
| M1 | 12 to 139 by their texts, 140 to 151 |
| M2 to M6 | The message rules on every case of kind A, 54, 114 to 119, 140 to 151 |
| F1 to F5 | The check of both functions on every case of kind A, 9, 152 to 162 |
| L1, L2 | 17, 34, 52, 55, 133 to 139 |
| W1 to W7 | 1 to 3, 14, 18, 76, 112 |
| X1 to X3 | 163, 167 |

Number of cases: 168. Kind A: 157. Kind U: 6 (10, 55, 80, 151, 162, 163). Kind C: 4 (11, 165, 166, 167). Kind I: 1 (168).
