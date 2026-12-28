# 011-contracts-workflow: test cases

Design pass 1, iteration 1. The statement numbers refer to `spec.md`, section 6.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/contracts_workflow/` from the specification.
- **U**: unit test next to the code, written by the developer.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading the local diff between main and the task branch, `git diff main...HEAD` in the task worktree; no automated test.

Every expected value below was checked against a throwaway implementation of the interface, with the library versions of `Cargo.lock`.

## Conventions

- `read(text)` is `serde_saphyr::from_str::<Workflow>(text)`. “Reads” means it is `Ok`; “fails” means it is `Err`; “fails with X” means the `Display` text of the error contains X.
- `MIN` is this text, every line ending with a line feed:

  ```yaml
  format: 1
  name: w
  steps:
    - id: a
      run: echo
  ```

- `MINV` is the value that `MIN` reads to: a `Workflow` with `format: FormatVersion::V1`, the name `w`, one step with the id `a` and the command `echo`, and every other field `None` or empty, in the workflow and in the step. A test builds it as a struct literal that names every field.
- `T(line, …)` is `MIN` followed by the given lines, each ending with a line feed. They are top-level lines.
- `S(line, …)` is `MIN` followed by the given lines, each indented by four spaces and ending with a line feed. They continue the one step.
- A document in braces, such as `{format: 1, name: w, steps: []}`, is the whole text: YAML in flow style, on one line.
- `EXAMPLE` is the text of `spec.md`, section 3.2.
- `secs(n)` is `Duration::from_secs(n)`, `nz(n)` is `NonZeroU32::new(n).unwrap()`, `num("…")` is `ParamValue::Number(serde_json::from_str("…").unwrap())`, and `text("…")` is `ParamValue::String` of that text.
- `EXPECTING` is the text `expected a parameter value: a string, a number or a boolean`.
- The JSON value of a document is `serde_saphyr::from_str::<serde_json::Value>(text)`. “Passes the schema” means that `jsonschema::validator_for(&serde_json::to_value(workflow_schema()).unwrap()).unwrap().is_valid(&value)` is true.
- `settings(t, a, d, b, g, r)` is `StepSettings { timeout: t, attempts: nz(a), delay: secs(d), backoff: nz(b), grace: secs(g), safe_to_restart: r }`.

Named documents:

`NULLS`:

```yaml
format: 1
name: w
description:
schedule: ~
concurrency: null
defaults:
notify:
steps:
  - id: a
    run: echo
    workdir:
    timeout: ~
    retries:
    grace: null
    pool:
    probe:
    check:
    safe_to_restart:
```

`SCALARS`:

```yaml
format: 1
name: 2026
steps:
  - id: 123
    run: true
    workdir: 1.50
    probe: no
    pool: 7
    needs: [1, 2]
    check:
      file: 0x10
      schema: 1e3
```

`LITERAL`:

```yaml
format: 1
name: w
steps:
  - id: a
    run: |
      set -e
      uv run a.py
```

`FOLDED`:

```yaml
format: 1
name: w
steps:
  - id: a
    run: >-
      uv run a.py
      --all
```

## Document sets

`LATER`, ten documents, in the order of `LATER_FIELDS`:

1. `T("run_after: {workflows: [portal-export]}")`
2. `T("schedule: {cron: \"0 3 * * *\", catchup: false}")`
3. `T("schedule: {cron: \"0 3 * * *\", max_catchup: 7}")`
4. `S("when: {step: decide, key: route, equals: full}")`
5. `S("trigger: any_success")`
6. `S("start: ./start_job.sh")`
7. `S("poll: {run: ./check_job.sh, interval: 60s}")`
8. `S("image: \"python:3.13\"")`
9. `S("compose: {file: compose.yml, service: main}")`
10. `T("notify: {stalled: [{run: ./notify_slack.sh}]}")`

`VALID`, seventeen documents:

1. `MIN`
2. `EXAMPLE`
3. `{format: 1, name: w, steps: []}`
4. `NULLS`
5. `T("vars: []", "params: {}", "on_success: []", "on_failure: []", "always: []")`
6. `T("concurrency: {}", "notify: {}", "defaults: {}")`
7. `T("concurrency: {max_runs: 4294967295, on_overlap: queue}")`
8. `T("notify: {mode: replace, failed: [], recovered: [{run: ./y.sh, workdir: hooks, timeout: 1m, secrets: [S]}]}")`
9. `T("schedule: {cron: x, timezone: ~, enabled: ~}", "defaults: {timeout: ~, retries: {attempts: ~, delay: ~, backoff: ~}}")`
10. `T("params: {limit: {type: number, default: 100}, ratio: {type: number, default: 0.5}, label: {type: string, default: \"2026\"}, dry: {type: bool, default: true, description: Change nothing}}")`
11. `T("params: {p: {type: bool, default: eu}}")`
12. `T("params: {p: {type: choice, choices: [a, a], default: b}}")`
13. `S("timeout: 0s", "grace: 0s", "retries: {attempts: 2, delay: 1d, backoff: 3}")`
14. `S("needs: [nope]", "secrets: [A, A]", "workdir: /etc", "probe: \"\"")`
15. `T("schedule: {cron: not a cron, timezone: Mars/Olympus, enabled: false}")`
16. `{format: 1, name: "null", steps: [{id: "null", run: "null", workdir: "~"}]}`
17. `LITERAL`

`INVALID`, sixty-three documents:

1. `T("timout: 1m")`
2. `S("timout: 1m")`
3. `T("schedule: {cron: x, zone: UTC}")`
4. `T("concurrency: {max: 1}")`
5. `T("defaults: {grace: 1m}")`
6. `T("defaults: {retries: {tries: 3}}")`
7. `S("check: {file: a, schema: b, mode: x}")`
8. `T("on_success: [{run: x, retries: {attempts: 2}}]")`
9. `T("notify: {failed: [{run: x, needs: [a]}]}")`
10. `T("params: {p: {type: string, default: x, required: true}}")`
11. `{name: w, steps: []}`
12. `{format: 1, steps: []}`
13. `{format: 1, name: w}`
14. `{format: 1, name: w, steps: [{run: echo}]}`
15. `{format: 1, name: w, steps: [{id: a}]}`
16. `T("schedule: {enabled: true}")`
17. `T("on_success: [{workdir: hooks}]")`
18. `S("check: {schema: s.json}")`
19. `T("params: {p: {default: x}}")`
20. `T("params: {p: {type: string}}")`
21. `{format: 2, name: w, steps: []}`
22. `{format: 0, name: w, steps: []}`
23. `{format: "1", name: w, steps: []}`
24. `{format: 1, name: Portal, steps: []}`
25. `{format: 1, name: w, steps: [{id: Fetch data, run: echo}]}`
26. `S("needs: [a.b]")`
27. `S("pool: Browsers")`
28. `S("secrets: [portal_token]")`
29. `T("vars: [9LIVES]")`
30. `T("params: {Region: {type: string, default: x}}")`
31. `S("timeout: 30")`
32. `S("timeout: 1h30m")`
33. `T("defaults: {retries: {delay: 0.5s}}")`
34. `S("retries: {attempts: 0}")`
35. `S("retries: {backoff: 1.5}")`
36. `T("concurrency: {max_runs: 0}")`
37. `T("concurrency: {max_runs: -1}")`
38. `T("concurrency: {max_runs: 4294967296}")`
39. `T("concurrency: {on_overlap: wait}")`
40. `T("notify: {mode: append}")`
41. `T("params: {p: {type: boolean, default: true}}")`
42. `T("params: {p: {type: string, default: ~}}")`
43. `T("params: {p: {type: string, default: [a]}}")`
44. `T("vars:")`
45. `S("needs: ~")`
46. `T("vars: PORTAL")`
47. `{format: 1, name: w, steps: {a: {run: echo}}}`
48. `S("retries: [3, 30s, 2]")`
49. `T("on_success: [./a.sh]")`
50. `S("safe_to_restart: \"true\"")`
51. `{format: 1, name: ~, steps: []}`
52. The two lines `- a` and `- b`
53. The one line `hello`
54. to 63. The ten documents of `LATER`

`UNCHECKED`, twenty-four documents, which show the points of R14. Every document built on `MIN` also has a step without any timeout:

1. `{format: 1, name: w, steps: []}`
2. `{format: 1, name: w, steps: [{id: a, run: echo}, {id: a, run: echo}]}`
3. `S("needs: [nope]")`
4. `S("needs: [a]")`
5. `S("needs: [b, b]")`
6. `{format: 1, name: w, steps: [{id: a, run: ""}]}`
7. `{format: 1, name: w, steps: [{id: a, run: "  "}]}`
8. `S("probe: \"\"")`
9. `S("timeout: 0s")`
10. `S("workdir: /etc")`
11. `S("workdir: ../x")`
12. `S("workdir: \"\"")`
13. `S("check: {file: /etc/passwd, schema: ../s.json}")`
14. `S("secrets: [A, A]")`
15. `T("vars: [A, A]")`
16. `T("schedule: {cron: not a cron, timezone: Mars/Olympus}")`
17. `T("schedule: {cron: \"\"}")`
18. `T("params: {p: {type: bool, default: eu}}")`
19. `T("params: {p: {type: string, choices: [a], default: a}}")`
20. `T("params: {p: {type: choice, default: a}}")`
21. `T("params: {p: {type: choice, choices: [a, a], default: b}}")`
22. `T("on_success: [{run: \"\", timeout: 0s}]")`
23. `T("description: \"\"")`
24. `T("on_failure: [{run: x}]")`

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from `pero_contracts::workflow`: `Concurrency`, `Defaults`, `EnvNameError`, `Hook`, `LaterField`, `LaterPlace`, `Notify`, `NotifyMode`, `OnOverlap`, `ParamDef`, `ParamName`, `ParamNameError`, `ParamType`, `ParamValue`, `ParamValueError`, `PoolName`, `ResultCheck`, `Retries`, `Schedule`, `SecretName`, `Step`, `StepSettings`, `VarName`, `Workflow`, `DEFAULT_GRACE`, `LATER_FIELDS`, `WORKFLOW_FORMAT`, `later_field`, `workflow_schema` | It compiles | G1 | A |
| 2 | The local diff | Read `crates/pero-contracts/src/lib.rs` and `src/workflow/mod.rs` | `src/lib.rs` is unchanged; the submodules of `workflow` are declared without `pub`; `mod.rs` re-exports every item of section 5 and nothing else | G1, section 4 | R |
| 3 | None | For every type of section 5, a generic function that asks for `Send + Sync + Clone + Debug + PartialEq + Eq` is called with it; a second one that asks for `Copy` is called with `ParamType`, `OnOverlap`, `NotifyMode`, `Retries`, `StepSettings`, `LaterPlace`, `LaterField` | It compiles | G2 | A |

## Names

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 4 | None | `PoolName::new` and `parse::<PoolName>` with `browsers`, `a`, `0`, `a_b-c`, `9lives`, and 64 times `a` | Each is `Ok`; `as_str()` equals the input; `new` and `parse` give equal values | N1, N5 | A |
| 5 | None | `PoolName::new("")`; `new` with 65 times `a`; `"Browsers".parse::<PoolName>()`; `new("-a")` | `Err(NameError::Empty { what: "pool name" })`; `Err(NameError::TooLong { what: "pool name", value })` with the input; `Err(NameError::InvalidCharacter { what: "pool name", value: "Browsers", character: 'B', position: 0 })`; `InvalidCharacter` with `('-', 0)` | N1 | A |
| 6 | None | `ParamName::new` and `parse` with `region`, `full_refresh`, `a`, `a9`, `a_`, `a__b`, and 64 times `x` | Each is `Ok`; `as_str()` equals the input; `new` and `parse` give equal values | N2, N5 | A |
| 7 | None | `ParamName::new` with the empty string; 65 times `a`; 65 times `A`; 65 times `é`; 33 times `é` | `Err(ParamNameError::Empty)`; `TooLong { value }` with the input for the next three; `InvalidCharacter { character: 'é', position: 0, .. }` for the last, which is 66 bytes but 33 characters | N3 | A |
| 8 | None | `ParamName::new` and `parse` with `Region`, `9lives`, `_a`, `full-refresh`, `a.b`, `a b`, `abé`, `aB`, and `a` followed by a line feed | `Err(ParamNameError::InvalidCharacter { value, character, position })` with the input as `value` and `('R', 0)`, `('9', 0)`, `('_', 0)`, `('-', 4)`, `('.', 1)`, `(' ', 1)`, `('é', 2)`, `('B', 1)`, `('\n', 1)` | N2, N3 | A |
| 9 | None | The `Display` text of `ParamNameError::Empty`, of `ParamNameError::TooLong { value: "x" }` and of `ParamName::new("Region").unwrap_err()` | `the parameter name is empty`; `the parameter name "x" is longer than 64 characters`; `the parameter name "Region" has the character 'R' at position 0: a parameter name is made of a to z, 0 to 9 and '_', and starts with a letter` | N9 | A |
| 10 | None | `VarName` and `SecretName`: `new` and `parse` with `PORTAL_API_URL`, `A`, `A9`, `A_`, `A__B`, and 64 times `X` | Each is `Ok`; `as_str()` equals the input; `new` and `parse` give equal values | N4, N5 | A |
| 11 | None | `VarName::new("")`; `SecretName::new("")`; `VarName::new` with 65 times `A`; `SecretName::new` with 65 times `a`; `VarName::new` with 33 times `É` | `Err(EnvNameError::Empty { what: "variable name" })`; `Empty { what: "secret name" }`; `TooLong { what: "variable name", value }`; `TooLong { what: "secret name", value }`; `InvalidCharacter { what: "variable name", value, character: 'É', position: 0 }` | N4 | A |
| 12 | None | `VarName::new` and `parse::<SecretName>` with `portal`, `Portal`, `9LIVES`, `_A`, `A-B`, `A.B`, `A B`, `AÉ`, `A=B`, and `A` followed by a line feed | `Err(EnvNameError::InvalidCharacter { what, value, character, position })` with the `what` of the type, the input as `value`, and `('p', 0)`, `('o', 1)`, `('9', 0)`, `('_', 0)`, `('-', 1)`, `('.', 1)`, `(' ', 1)`, `('É', 1)`, `('=', 1)`, `('\n', 1)` | N4 | A |
| 13 | None | The `Display` text of `EnvNameError::Empty { what: "variable name" }`, of `EnvNameError::TooLong { what: "secret name", value: "X" }` and of `SecretName::new("portal").unwrap_err()` | `the variable name is empty`; `the secret name "X" is longer than 64 characters`; `the secret name "portal" has the character 'p' at position 0: such a name is made of A to Z, 0 to 9 and '_', and starts with a letter` | N9 | A |
| 14 | `PoolName` `browsers`, `ParamName` `full_refresh`, `VarName` `PORTAL_API_URL`, `SecretName` `PORTAL_TOKEN` | For each: `to_string()`, `as_ref()`, `borrow()` as `&str`, `clone().into_string()`, and `to_string().parse()`. Compare `PoolName` `a` with `b`, `ParamName` `a` with `a_`, `VarName` `A` with `B`, `SecretName` `A` with `A_` | The four texts equal the input, and the parsed value equals the original; in each pair the first is smaller | N5 | A |
| 15 | None | `serde_json::to_string` of `PoolName` `browsers`, `ParamName` `region`, `VarName` `BUCKET`, `SecretName` `TOKEN`, and `serde_json::from_str` of the results. `from_str::<PoolName>` of `"Browsers"`, `from_str::<ParamName>` of `"Region"`, `from_str::<VarName>` of `"bucket"`, `from_str::<SecretName>` of `""`. For each of the four types, `from_str` of `5`, `true`, `null`, `[]`, `{}` | The JSON strings `"browsers"`, `"region"`, `"BUCKET"`, `"TOKEN"`, and values equal to the originals. Four errors whose messages contain the `Display` text of `NameError::InvalidCharacter { what: "pool name", value: "Browsers", character: 'B', position: 0 }`, of `ParamNameError::InvalidCharacter { value: "Region", character: 'R', position: 0 }`, of `EnvNameError::InvalidCharacter { what: "variable name", value: "bucket", character: 'b', position: 0 }` and of `EnvNameError::Empty { what: "secret name" }`. Twenty errors | N6 | A |
| 16 | A `BTreeMap<ParamName, u8>` with `region` → 1 and `full_refresh` → 2 | `serde_json::to_string`; read it back; `get("region")`; read `{"Region":1}`; `serde_saphyr::from_str` of the two lines `region: 1` and `full_refresh: 2`. Also: a `BTreeMap<VarName, String>` with `BUCKET` → `b`: write it, `get("BUCKET")`, read `{"bucket":"b"}`; a `BTreeMap<PoolName, u8>` with `browsers` → 2: `get("browsers")`; a `BTreeMap<SecretName, u8>` with `TOKEN` → 1: `get("TOKEN")` | `{"full_refresh":2,"region":1}`; an equal map; `Some(&1)`; an error; a map equal to the first. `{"BUCKET":"b"}`; `Some` of `b`; an error. `Some(&2)`. `Some(&1)` | N7 | A |
| 17 | None | `schemars::schema_for!` of the four types, as JSON; `inline_schema()` of the four | Each root has exactly the keys `$schema`, `pattern`, `title`, `type`; `title` is the type name; `type` is `string`; `pattern` is `^[a-z0-9][a-z0-9_-]{0,63}$` for `PoolName`, `^[a-z][a-z0-9_]{0,63}$` for `ParamName`, `^[A-Z][A-Z0-9_]{0,63}$` for `VarName` and `SecretName`. `inline_schema()` is `true` for all four | N8 | A |

## Parameters

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 18 | None | For `ParamType::String`, `Number`, `Bool`, `Choice`: `to_string()`, `serde_json::to_string`, and `serde_json::from_str` of the result. `from_str::<ParamType>` of `"boolean"`, `"String"`, `""`, `1`, `null` | `string`, `number`, `bool`, `choice`; the same in JSON quotes; the original value. Five errors | P1 | A |
| 19 | None | `serde_json::to_string` and, from that text, `serde_json::from_str::<ParamValue>` for: `text("eu")`, `text("")`, `text("3")`, `Bool(true)`, `Bool(false)`, `Number(3.into())`, `num("-3")`, `num("0.5")`, `num("3.0")`, `Number(u64::MAX.into())`, `Number(i64::MIN.into())` | The texts `"eu"`, `""` (two quotes), `"3"` (with quotes), `true`, `false`, `3`, `-3`, `0.5`, `3.0`, `18446744073709551615`, `-9223372036854775808`; each reads back equal to the original | P2, P3 | A |
| 20 | None | Compare `num("3")` with `num("3.0")`, `text("3")` with `num("3")`, `text("true")` with `Bool(true)`; compare `num("0.5")` with `ParamValue::Number(serde_json::Number::from_f64(0.5).unwrap())` | The first three pairs are not equal; the last pair is equal | P4 | A |
| 21 | None | `serde_json::from_str::<ParamValue>` of `null`, `[]`, `[1]`, `{}`, `{"a":1}` | Each is an error whose message contains `EXPECTING` | P3 | A |
| 22 | None | `serde_saphyr::from_str::<ParamValue>` of the plain scalars `true`, `false`, `3`, `-3`, `0`, `0.5`, `-2.25`, `eu`, `hello world`, `2026-12-25`, `10m`, `18446744073709551615`, `-9223372036854775808` | `Bool(true)`, `Bool(false)`, `Number(3.into())`, `num("-3")`, `num("0")`, `num("0.5")`, `num("-2.25")`, `text("eu")`, `text("hello world")`, `text("2026-12-25")`, `text("10m")`, `Number(u64::MAX.into())`, `Number(i64::MIN.into())` | P5, P3 | A |
| 23 | None | `serde_saphyr::from_str::<ParamValue>` of the quoted scalars `"3"`, `'true'`, `""`, `"null"` | `text("3")`, `text("true")`, `text("")`, `text("null")` | P5 | A |
| 24 | None | `serde_saphyr::from_str::<ParamValue>` of `null`, `~`, `[1, 2]`, `{a: 1}`, `18446744073709551616`, `-9223372036854775809` | Each is an error whose `Display` text contains `EXPECTING` | P5, P3 | A |
| 25 | A `serde::de::value::F64Deserializer` with the error type `serde::de::value::Error`, made with `IntoDeserializer` | `ParamValue::deserialize` with `f64::NAN`, `f64::INFINITY`, `f64::NEG_INFINITY`, and with `1.5` | Three errors whose messages contain `EXPECTING`; `num("1.5")` | P3 | A |
| 26 | The deserializers of `serde::de::value` for `i128`, `u128`, `u32`, `i8`, `f32` and `()` | `ParamValue::deserialize` with `7i128`; `-7i128`; `u64::MAX as u128`; `u64::MAX as u128 + 1`; `i64::MIN as i128 - 1`; `7u32`; `-7i8`; `0.5f32`; `()` | `num("7")`; `num("-7")`; `Number(u64::MAX.into())`; an error with `EXPECTING`; an error with `EXPECTING`; `num("7")`; `num("-7")`; `num("0.5")`; an error with `EXPECTING` | P3 | A |
| 27 | `def(t, c)` is a `ParamDef` with `kind: t`, `choices: c`, `default: Bool(false)`, `description: None` | `def(String, []).check_value` of `text("eu")`, `text("")`, `text("3")`; `def(Number, [])` of `Number(3.into())`, `num("0.5")`, `num("-3")`; `def(Bool, [])` of `Bool(true)`, `Bool(false)`; `def(Choice, [eu, us])` of `text("eu")`, `text("us")`; `def(String, [eu])` of `text("asia")`; `def(Number, [eu])` of `Number(3.into())` | Each is `Ok(())` | P6 | A |
| 28 | The same `def`, with `choices` `[eu, us]` | `check_value` for the pairs of type and value: `String` with `Number(3.into())` and with `Bool(true)`; `Number` with `text("eu")`, with `text("3")` and with `Bool(true)`; `Bool` with `text("true")` and with `Number(3.into())`; `Choice` with `Number(3.into())` and with `Bool(true)` | Each is `Err(ParamValueError::WrongType { expected, value })` with the type of the definition and a value equal to the argument | P6 | A |
| 29 | The same `def` | `def(Choice, [eu, us]).check_value` of `text("asia")`, `text("EU")`, `text("")`; `def(Choice, []).check_value(&text("eu"))` | `Err(ParamValueError::NotAChoice { value, choices })` with the text of the argument and `choices` equal to `["eu", "us"]` for the first three and to the empty list for the last | P6 | A |
| 30 | None | The `Display` text of `WrongType { expected: Number, value: text("eu") }`; of `WrongType { expected: String, value: Number(3.into()) }`; of `WrongType { expected: Choice, value: Bool(true) }`; of `WrongType { expected: Bool, value: num("0.5") }`; of `NotAChoice { value: "asia", choices: ["eu", "us"] }`; of `NotAChoice` with the value `a"b` (three characters) and no choices | `the value "eu" does not match the parameter type number`; `the value 3 does not match the parameter type string`; `the value true does not match the parameter type choice`; `the value 0.5 does not match the parameter type bool`; `the value "asia" is not one of the choices ["eu","us"]`; `the value "a\"b" is not one of the choices []` | P7 | A |
| 31 | `schema = schemars::schema_for!(ParamValue)` as JSON | Read `type`, `title`, `description`; `ParamValue::inline_schema()`; validate `"eu"`, `3`, `0.5`, `true`, `null`, `[1]`, `{}` against it with `jsonschema` | `type` is a list with exactly `boolean`, `number`, `string`; `title` is `ParamValue`; `description` is not empty; `inline_schema()` is `false`; the first four values are valid, the last three are not | P8 | A |
| 32 | None | `w = read(VALID 10)`; then `read` of `T("params: {p: {type: string, default: }}")`, `T("params: {p: {type: string, default: ~}}")`, `T("params: {p: {type: string, default: [a]}}")`, `T("params: {p: {type: string, default: {a: b}}}")` | `w.params` has four entries with the keys in the order `dry`, `label`, `limit`, `ratio`; `w.params["limit"]` equals `ParamDef { kind: Number, choices: [], default: Number(100.into()), description: None }`; the default of `ratio` is `num("0.5")` and of `label` is `text("2026")`; `w.params["dry"]` equals `ParamDef { kind: Bool, choices: [], default: Bool(true), description: Some("Change nothing") }`. The four other documents fail with `EXPECTING` | P9, P5, R11 | A |

## Reading a workflow

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 33 | None | `read(MIN)`; `read("{format: 1, name: w, steps: [{id: a, run: echo}]}")` | Both equal `MINV` | R1, G4 | A |
| 34 | None | `w = read(EXAMPLE)` | The values listed under “Case 34” below | R2 | A |
| 35 | None | `read` of each document listed under “Case 35” | Each fails with ``unknown field `NAME` `` for the name given next to it | R3 | A |
| 36 | None | `read` of each document listed under “Case 36” | Each fails with ``missing field `NAME` `` for the name given next to it | R4 | A |
| 37 | None | `read(NULLS)`; `a = read` of the document given under “Case 37”; `b = read(VALID 6)` | `NULLS` reads to `MINV`. `a` and `b` hold the values listed under “Case 37” | R5 | A |
| 38 | None | `read(VALID 5)`; `read(S("needs: []", "secrets: []"))`; `c = read(T("notify: {failed: [], recovered: []}", "params: {p: {type: choice, choices: [], default: x}}"))`; `read` of each document listed under “Case 38” | The first two equal `MINV`. `c.notify` is `Some(Notify { mode: None, failed: [], recovered: [] })` and `c.params["p"].choices` is empty. Each listed document fails | R6 | A |
| 39 | None | `read` of `{format: F, name: w, steps: []}` with F = `2`, `4294967295`, `0`, `"1"`, `1.0`, `v1`, `-1`, `4294967296`, `~`, `[1]`, `1`. `serde_json::from_str::<Workflow>` of `{"format":2,"name":"w","steps":[]}`, of `{"format":"1","name":"w","steps":[]}` and of `{"format":1.0,"name":"w","steps":[]}` | `2` fails with `format version 2 is newer than this version of Pero reads (up to 1)`, which is the `Display` text of `FormatVersionError::Unsupported { found: 2, newest: 1 }`; `4294967295` fails with `format version 4294967295 is newer than this version of Pero reads (up to 1)`; `0` fails with `format version 0 is not valid: versions start at 1`; the next seven fail; `1` reads with `format == WORKFLOW_FORMAT`. The first JSON text fails with the same message as `2`; the other two fail | R7 | A |
| 40 | V is each of `0`, `-1`, `1.5`, `"3"`, `three`, `4294967296`, `[3]` | `read` of `S("retries: {attempts: V}")`, `S("retries: {backoff: V}")`, `T("defaults: {retries: {attempts: V}}")`, `T("defaults: {retries: {backoff: V}}")`, `T("concurrency: {max_runs: V}")`. Then `d = read(T("concurrency: {max_runs: 4294967295}", "defaults: {retries: {attempts: 4294967295, backoff: 4294967295}}"))` and `e = read(S("retries: {attempts: 1, backoff: 1}"))` | All thirty-five fail. `d.concurrency` has `max_runs == Some(nz(u32::MAX))`, and `d.defaults` has `retries == Some(Retries { attempts: Some(nz(u32::MAX)), delay: None, backoff: Some(nz(u32::MAX)) })`. `e.steps[0].retries == Some(Retries { attempts: Some(nz(1)), delay: None, backoff: Some(nz(1)) })` | R8 | A |
| 41 | None | `read` of `T("concurrency: {on_overlap: X}")` with X = `wait`, `Skip`, `skip`, `queue`, `[skip]`; of `T("notify: {mode: X}")` with X = `append`, `EXTEND`, `extend`, `replace`, `{extend: 1}`; of `T("params: {p: {type: boolean, default: true}}")`, `T("params: {p: {type: integer, default: 1}}")`, `T("params: {p: {type: String, default: x}}")`; of `T("params: {p: {type: X, default: x}}")` with X = `string`, `number`, `bool`, `choice` | `wait`, `Skip`, `append`, `EXTEND`, `boolean`, `integer` and `String` fail with ``unknown variant `X` ``. `skip` and `queue` read as `Some(OnOverlap::Skip)` and `Some(OnOverlap::Queue)`; `extend` and `replace` as `Some(NotifyMode::Extend)` and `Some(NotifyMode::Replace)`; the last four read with `kind` equal to `String`, `Number`, `Bool`, `Choice`. `[skip]` and `{extend: 1}` fail | R9 | A |
| 42 | None | `read` of each document listed under “Case 42”; `f = read(S("timeout: 0s", "grace: 0s", "retries: {delay: 1d}"))`; `g = read(T("defaults: {timeout: 90m}"))` | Each listed document fails with the text next to it. `f.steps[0]` has `timeout == Some(Duration::ZERO)`, `grace == Some(Duration::ZERO)` and a `retries` with `delay == Some(secs(86_400))`. `g.defaults` has `timeout == Some(secs(5400))` | R10 | A |
| 43 | None | `read` of each document listed under “Case 43” | Each fails with the `Display` text of the error next to it | R11 | A |
| 44 | None | `read` of each document listed under “Case 44” | Each fails | R12 | A |
| 45 | None | `read` of: the two lines `- a` and `- b`; the line `hello`; the empty text; the line `~`; the line `[]`; the line `42` | Each fails | R13 | A |
| 46 | None | `serde_json::from_str::<Workflow>` of the texts listed under “Case 46” | As listed there | R15 | A |
| 47 | None | For each document of `UNCHECKED`: `read`, and validate its JSON value. Then, on `u18 = read(UNCHECKED 18)` and `u20 = read(UNCHECKED 20)`, call `check_value` of the parameter `p` with its own default; look at `read(UNCHECKED 2).steps` and at `read(UNCHECKED 5).steps[0].needs` | Every document reads and passes the schema. `u18` gives `Err(WrongType { expected: Bool, value: text("eu") })`; `u20` gives `Err(NotAChoice { value: "a", choices: [] })`. The steps of document 2 are two equal steps; the `needs` of document 5 has two entries | R14, S11, P6 | A |

### Case 34

- `w.format == FormatVersion::V1`; `w.name` is `portal-export`; `w.description` is `Some("Daily data export from the portal")`; `w.vars` is one `VarName`, `PORTAL_API_URL`.
- `w.params` has two entries. `full_refresh` equals `ParamDef { kind: Bool, choices: [], default: Bool(false), description: Some("Reload all data") }`. `region` equals `ParamDef { kind: Choice, choices: ["eu", "us"], default: text("eu"), description: None }`.
- `w.schedule == Some(Schedule { cron: "0 3 * * *", timezone: Some("Europe/Warsaw"), enabled: Some(true) })`.
- `w.concurrency == Some(Concurrency { max_runs: Some(nz(1)), on_overlap: Some(OnOverlap::Skip) })`.
- `w.defaults == Some(Defaults { timeout: Some(secs(600)), retries: Some(Retries { attempts: Some(nz(3)), delay: Some(secs(30)), backoff: Some(nz(2)) }) })`.
- `w.steps` has four steps. Fields not named here are `None` or empty.
  - `fetch`: `workdir: Some("tasks/portal")`, `run: "uv run fetch.py"`, `secrets: [PORTAL_TOKEN]`, `probe: Some("uv run fetch.py --check")`, `check: Some(ResultCheck { file: "result.json", schema: "schemas/fetch.schema.json" })`.
  - `decide`: `needs: [fetch]`, `workdir: Some("tasks/portal")`, `run: "uv run decide.py"`, `timeout: Some(secs(60))`.
  - `scrape`: `needs: [decide]`, `workdir: Some("tasks/agent")`, `run: "npx scrape-agent"`, `timeout: Some(secs(1800))`, `retries: Some(Retries { attempts: Some(nz(1)), delay: None, backoff: None })`, `grace: Some(secs(120))`, `pool: Some` of `browsers`, `safe_to_restart: Some(false)`.
  - `publish`: `needs: [scrape]`, `workdir: Some("./publish")`, `run: "uv run publish.py --region $PERO_PARAM_REGION"`.
- `w.on_success == [Hook { workdir: None, run: "./archive_files.sh", timeout: None, secrets: [] }]`; `w.on_failure` is the same with `./quarantine_files.sh`; `w.always == [Hook { workdir: None, run: "./cleanup.sh", timeout: Some(secs(300)), secrets: [] }]`.
- With `slack = Hook { workdir: Some("hooks"), run: "./notify_slack.sh", timeout: None, secrets: [SLACK_WEBHOOK] }`: `w.notify == Some(Notify { mode: Some(NotifyMode::Extend), failed: [slack, Hook { workdir: None, run: "./start_investigation_agent.sh", timeout: None, secrets: [] }], recovered: [slack] })`.

The steps `fetch`, `decide` and `scrape` are compared as whole `Step` values, built as struct literals.

### Case 35

| Document | NAME |
| --- | --- |
| `T("timout: 1m")` | `timout` |
| `T("version: 3")` | `version` |
| `T("timeout: 1m")` | `timeout` |
| `S("timout: 1m")` | `timout` |
| `S("description: Fetch")` | `description` |
| `T("schedule: {cron: x, zone: UTC}")` | `zone` |
| `T("concurrency: {max: 1}")` | `max` |
| `T("defaults: {workdir: x}")` | `workdir` |
| `T("defaults: {grace: 1m}")` | `grace` |
| `T("defaults: {retries: {tries: 3}}")` | `tries` |
| `S("retries: {tries: 3}")` | `tries` |
| `S("check: {file: a, schema: b, mode: x}")` | `mode` |
| `T("on_success: [{run: x, retries: {attempts: 2}}]")` | `retries` |
| `T("on_failure: [{run: x, id: h}]")` | `id` |
| `T("always: [{run: x, pool: p}]")` | `pool` |
| `T("notify: {on_failure: [{run: x}]}")` | `on_failure` |
| `T("notify: {failed: [{run: x, needs: [a]}]}")` | `needs` |
| `T("params: {p: {type: string, default: x, required: true}}")` | `required` |

The eighteen documents cover all ten file types.

### Case 36

| Document | NAME |
| --- | --- |
| `{name: w, steps: []}` | `format` |
| `{format: 1, steps: []}` | `name` |
| `{format: 1, name: w}` | `steps` |
| `{format: 1, name: w, steps: [{run: echo}]}` | `id` |
| `{format: 1, name: w, steps: [{id: a}]}` | `run` |
| `T("schedule: {enabled: true}")` | `cron` |
| `T("on_success: [{workdir: hooks}]")` | `run` |
| `T("notify: {failed: [{timeout: 1m}]}")` | `run` |
| `S("check: {schema: s.json}")` | `file` |
| `S("check: {file: r.json}")` | `schema` |
| `T("params: {p: {default: x}}")` | `type` |
| `T("params: {p: {type: string}}")` | `default` |

### Case 37

`a` is read from `T("schedule: {cron: x, timezone: ~, enabled: ~}", "concurrency: {max_runs: ~, on_overlap: ~}", "defaults: {timeout: ~, retries: {attempts: ~, delay: ~, backoff: ~}}", "notify: {mode: ~}", "params: {p: {type: string, default: x, description: ~}}", "on_success: [{run: x, workdir: ~, timeout: ~}]")`:

- `a.schedule == Some(Schedule { cron: "x", timezone: None, enabled: None })`
- `a.concurrency == Some(Concurrency { max_runs: None, on_overlap: None })`
- `a.defaults == Some(Defaults { timeout: None, retries: Some(Retries { attempts: None, delay: None, backoff: None }) })`
- `a.notify == Some(Notify { mode: None, failed: [], recovered: [] })`
- `a.params["p"].description == None`
- `a.on_success == [Hook { workdir: None, run: "x", timeout: None, secrets: [] }]`

`b` is read from `VALID` 6:

- `b.concurrency == Some(Concurrency { max_runs: None, on_overlap: None })`
- `b.defaults == Some(Defaults { timeout: None, retries: None })`
- `b.notify == Some(Notify { mode: None, failed: [], recovered: [] })`
- `b != MINV`

### Case 38

Each of these fails: `T("vars:")`, `T("vars: ~")`, `T("params:")`, `T("on_success:")`, `T("on_failure: null")`, `T("always: ~")`, `T("notify: {failed: ~}")`, `T("notify: {recovered: ~}")`, `S("needs:")`, `S("secrets: ~")`, `T("params: {p: {type: choice, default: x, choices: ~}}")`, `{format: 1, name: w, steps: ~}`, `T("vars: PORTAL")`, `S("needs: b")`, `S("secrets: TOKEN")`, `T("on_success: ./a.sh")`, `T("params: {p: {type: choice, default: x, choices: x}}")`.

### Case 42

| Document | Fails with |
| --- | --- |
| `S("timeout: 30")` | `duration "30" is malformed` |
| `S("timeout: 1h30m")` | `duration "1h30m" is malformed` |
| `S("grace: 5 s")` | `duration "5 s" is malformed` |
| `T("defaults: {timeout: ten}")` | `duration "ten" is malformed` |
| `T("defaults: {retries: {delay: 0.5s}}")` | `duration "0.5s" is malformed` |
| `S("retries: {delay: 500ms}")` | `duration "500ms" is malformed` |
| `T("on_success: [{run: x, timeout: 1w}]")` | `duration "1w" is malformed` |
| `S("timeout: 18446744073709551616s")` | `duration "18446744073709551616s" is too large` |

### Case 43

| Document | Error whose `Display` text the message contains |
| --- | --- |
| `{format: 1, name: Portal, steps: []}` | `NameError::InvalidCharacter { what: "workflow name", value: "Portal", character: 'P', position: 0 }` |
| `{format: 1, name: w, steps: [{id: Fetch data, run: echo}]}` | `NameError::InvalidCharacter { what: "step id", value: "Fetch data", character: 'F', position: 0 }` |
| `S("needs: [a.b]")` | `NameError::InvalidCharacter { what: "step id", value: "a.b", character: '.', position: 1 }` |
| `S("pool: Browsers")` | `NameError::InvalidCharacter { what: "pool name", value: "Browsers", character: 'B', position: 0 }` |
| `S("pool: \"\"")` | `NameError::Empty { what: "pool name" }` |
| `S("secrets: [portal_token]")` | `EnvNameError::InvalidCharacter { what: "secret name", value: "portal_token", character: 'p', position: 0 }` |
| `T("on_success: [{run: x, secrets: [A-B]}]")` | `EnvNameError::InvalidCharacter { what: "secret name", value: "A-B", character: '-', position: 1 }` |
| `T("vars: [PORTAL_API_URL, 9LIVES]")` | `EnvNameError::InvalidCharacter { what: "variable name", value: "9LIVES", character: '9', position: 0 }` |
| `T("params: {Region: {type: string, default: x}}")` | `ParamNameError::InvalidCharacter { value: "Region", character: 'R', position: 0 }` |
| `T("params: {full-refresh: {type: bool, default: true}}")` | `ParamNameError::InvalidCharacter { value: "full-refresh", character: '-', position: 4 }` |

### Case 44

Each of these fails: `S("retries: [3, 30s, 2]")`, `S("retries: 3")`, `S("check: [a, b]")`, `S("check: result.json")`, `T("schedule: \"0 3 * * *\"")`, `T("concurrency: 1")`, `T("defaults: 10m")`, `T("on_success: [./a.sh]")`, `T("on_success: {run: ./a.sh}")`, `T("notify: [{run: x}]")`, `T("params: [{name: p}]")`, `T("params: {p: string}")`, `{format: 1, name: w, steps: {a: {run: echo}}}`, `{format: 1, name: w, steps: [a]}`, `{format: 1, name: w, steps: [[a]]}`, `{format: 1, name: w, steps: [{id: a, run: [echo, a]}]}`, `{format: 1, name: w, steps: [{id: {a: b}, run: echo}]}`, `S("workdir: [x]")`, `{format: 1, name: [w], steps: []}`.

### Case 46

Read equal to `MINV`:

- `{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}`
- `{"format":1,"name":"w","description":null,"vars":[],"steps":[{"id":"a","run":"echo","timeout":null,"needs":[]}]}`

Fail with the text given:

| JSON text | Message contains |
| --- | --- |
| `{"format":1,"name":"w","name":"v","steps":[]}` | ``duplicate field `name` `` |
| `{"format":1,"name":"w","steps":[{"id":"a","run":"x","run":"y"}]}` | ``duplicate field `run` `` |
| `{"format":1,"name":"w","steps":[{"id":"a","run":"x","when":{}}]}` | ``unknown field `when` `` |
| `{"format":1,"name":"w","steps":[],"timout":"1m"}` | ``unknown field `timout` `` |
| `{"format":1,"name":"w"}` | ``missing field `steps` `` |

Fail:

- `{"format":1,"name":"w","steps":[{"id":7,"run":"x"}]}`
- `{"format":1,"name":"w","steps":[{"id":"a","run":7}]}`
- `{"format":1,"name":"w","steps":[{"id":"a","run":true}]}`
- `{"format":1,"name":"w","steps":[{"id":"a","run":"x","timeout":30}]}`
- `{"format":1,"name":"w","steps":[{"id":"a","run":"x","needs":null}]}`
- `{"format":1,"name":"w","steps":[{"id":"a","run":"x","safe_to_restart":"true"}]}`
- `{"format":1,"name":"w","steps":[{"id":"a","run":"x","retries":{"attempts":"3"}}]}`
- `{"format":1,"name":7,"steps":[]}`
- `{"format":1,"name":"w","steps":[],"description":12}`
- `{"format":1,"name":"w","steps":null}`

## YAML scalars

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 48 | None | `w = read(SCALARS)` | `w.name` is `2026`. The step has the id `123`, `run == "true"`, `workdir == Some("1.50")`, `probe == Some("no")`, the pool `7`, `needs` equal to the two ids `1` and `2`, and `check == Some(ResultCheck { file: "0x10", schema: "1e3" })` | Y1 | A |
| 49 | None | `w = read(T("description: 12", "schedule: {cron: 5, timezone: 0}", "params: {p: {type: choice, choices: [1, true, x], default: x, description: false}}", "on_success: [{run: 0, workdir: 1}]"))`; `q = read` of the one line `{format: 1, name: "w", steps: [{id: 'a', run: "echo \"hi\""}]}` | `w.description == Some("12")`; `w.schedule == Some(Schedule { cron: "5", timezone: Some("0"), enabled: None })`; the choices of `p` are `["1", "true", "x"]` and its description is `Some("false")`; `w.on_success[0]` has `run == "0"` and `workdir == Some("1")`. `q` has the name `w`, the step id `a` and the command `echo "hi"`, nine characters with the two quotes | Y1 | A |
| 50 | None | `read` of `{format: 1, name: ~, steps: []}`; `{format: 1, name: null, steps: []}`; the three lines `format: 1`, `name:`, `steps: []`; `{format: 1, name: w, steps: [{id: a, run: ~}]}`; `{format: 1, name: w, steps: [{id: ~, run: echo}]}`; `MIN` with its last line replaced by `    run:`; `S("needs: [~]")`; `S("secrets: [~]")`; `T("vars: [~]")`; `T("schedule: {cron: ~}")`; `S("check: {file: ~, schema: s.json}")`. Then `n = read(VALID 16)` | The eleven documents fail. `n` has the name `null`, and its step has the id `null`, `run == "null"` and `workdir == Some("~")` | Y2 | A |
| 51 | None | `read(LITERAL)`; `read(FOLDED)` | The `run` of the first is `set -e`, a line feed, `uv run a.py`, a line feed. The `run` of the second is `uv run a.py --all` | Y3 | A |
| 52 | None | `read` of `S("safe_to_restart: true")`, `S("safe_to_restart: false")`, `T("schedule: {cron: x, enabled: false}")`, `T("schedule: {cron: x, enabled: true}")`; then of `S("safe_to_restart: \"true\"")`, `S("safe_to_restart: 1")`, `S("safe_to_restart: maybe")`, `S("safe_to_restart: [true]")`, `T("schedule: {cron: x, enabled: 0}")`, `T("schedule: {cron: x, enabled: 'false'}")` | `Some(true)`, `Some(false)`, `Some(false)`, `Some(true)` in the field that was set. The six others fail | Y4 | A |

## Effective settings

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 53 | `w = read(MIN)` | `w.max_runs()`, `w.on_overlap()`, `w.notify_mode()`, `w.step_settings(&w.steps[0])`; the constants `WORKFLOW_FORMAT` and `DEFAULT_GRACE` | `nz(1)`; `OnOverlap::Skip`; `NotifyMode::Extend`; `settings(None, 1, 0, 1, 60, false)`. `WORKFLOW_FORMAT == FormatVersion::V1`, with `get() == 1`; `DEFAULT_GRACE == secs(60)` | E1, E2, E3, E5, E8 | A |
| 54 | `w = read(EXAMPLE)` | `w.step_settings` of the four steps; `w.hook_timeout` of `w.on_success[0]`, `w.on_failure[0]`, `w.always[0]`, and of the first command of `notify.failed` and of `notify.recovered`; `w.max_runs()`, `w.on_overlap()`, `w.notify_mode()`, `is_enabled()` of the schedule | `fetch`: `settings(Some(secs(600)), 3, 30, 2, 60, false)`; `decide`: `settings(Some(secs(60)), 3, 30, 2, 60, false)`; `scrape`: `settings(Some(secs(1800)), 1, 30, 2, 120, false)`; `publish`: `settings(Some(secs(600)), 3, 30, 2, 60, false)`. The hook timeouts are `Some(secs(600))`, `Some(secs(600))`, `Some(secs(300))`, `Some(secs(600))`, `Some(secs(600))`. `nz(1)`, `Skip`, `Extend`, `true` | E1 to E5, E7 | A |
| 55 | `x = read("{format: 1, name: w, defaults: {retries: {delay: 10s}}, steps: [{id: a, run: echo, retries: {backoff: 3}, safe_to_restart: true, grace: 0s}, {id: b, run: echo, retries: {attempts: 5, delay: 0s}}, {id: c, run: echo, timeout: 0s}]}")`; `y = read("{format: 1, name: w, defaults: {timeout: 10m, retries: {attempts: 3, delay: 30s, backoff: 2}}, steps: [{id: a, run: echo, retries: {}}, {id: b, run: echo, timeout: 1m, retries: {attempts: 1, delay: 0s, backoff: 1}}]}")` | `step_settings` of the three steps of `x` and of the two steps of `y` | `x`: `settings(None, 1, 10, 3, 0, true)`; `settings(None, 5, 0, 1, 60, false)`; `settings(Some(Duration::ZERO), 1, 10, 1, 60, false)`. `y`: `settings(Some(secs(600)), 3, 30, 2, 60, false)`; `settings(Some(secs(60)), 1, 0, 1, 60, false)` | E5 | A |
| 56 | None | `max_runs()`, `on_overlap()`, `notify_mode()` and `is_enabled()` of the schedule, where the document has one, for: (1) `T("concurrency: {max_runs: 4, on_overlap: queue}", "notify: {mode: replace}", "schedule: {cron: x, enabled: false}")`; (2) `T("concurrency: {}", "notify: {}", "schedule: {cron: x}")`; (3) `T("concurrency: {max_runs: 2}", "schedule: {cron: x, enabled: true}")`; (4) `T("concurrency: {on_overlap: queue}")` | (1) `nz(4)`, `Queue`, `Replace`, `false`; (2) `nz(1)`, `Skip`, `Extend`, `true`; (3) `nz(2)`, `Skip`, `Extend`, `true`; (4) `nz(1)`, `Queue`, `Extend` | E1 to E4 | A |
| 57 | `plain = Hook { workdir: None, run: "x", timeout: None, secrets: [] }`; `own` is the same with `timeout: Some(secs(5))`; `zero` the same with `timeout: Some(Duration::ZERO)`; `w = read(MIN)`; `d = read(T("defaults: {timeout: 10m}"))` | `w.hook_timeout` of `plain` and of `own`; `d.hook_timeout` of `plain`, of `own` and of `zero` | `None`, `Some(secs(5))`; `Some(secs(600))`, `Some(secs(5))`, `Some(Duration::ZERO)` | E7 | A |
| 58 | `d` as in case 57; `foreign` is a `Step` literal that is not in `d.steps`: id `other`, `run: "x"`, `timeout: Some(secs(u64::MAX))`, `retries: Some(Retries { attempts: Some(nz(u32::MAX)), delay: Some(secs(u64::MAX)), backoff: Some(nz(u32::MAX)) })`, `grace: Some(secs(u64::MAX))`, `safe_to_restart: Some(true)`, the rest `None` or empty | `d.step_settings(&foreign)` | `StepSettings { timeout: Some(secs(u64::MAX)), attempts: nz(u32::MAX), delay: secs(u64::MAX), backoff: nz(u32::MAX), grace: secs(u64::MAX), safe_to_restart: true }`, and no panic | E6, G3 | A |

## Later-wave fields

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 59 | None | Read `LATER_FIELDS`; for every entry call `later_field(entry.name)` | Ten entries, equal in order to the ten rows of L1, each compared as a whole `LaterField { place, name, feature }`. Every call returns `Some` of that same entry | L1, L2 | A |
| 60 | None | `later_field` of every first-version field name: `format`, `name`, `description`, `vars`, `params`, `schedule`, `concurrency`, `defaults`, `steps`, `on_success`, `on_failure`, `always`, `notify`, `cron`, `timezone`, `enabled`, `max_runs`, `on_overlap`, `timeout`, `retries`, `attempts`, `delay`, `backoff`, `id`, `needs`, `workdir`, `run`, `grace`, `secrets`, `pool`, `probe`, `check`, `safe_to_restart`, `file`, `schema`, `mode`, `failed`, `recovered`, `type`, `choices`, `default`; and of the empty string, `When`, `WHEN`, `when` followed by a space, `when` after a space, `catch_up`, `runafter`, `timout`, `é` | Each is `None` | L2 | A |
| 61 | None | For each document of `LATER`, with the entry of `LATER_FIELDS` at the same position: `read`, and validate its JSON value | It fails with ``unknown field `NAME` `` for the name of the entry, and it does not pass the schema | L3, S11 | A |
| 62 | The steps of the concept’s draft that use later-wave fields | `read` of `{format: 1, name: w, steps: [{id: transform, needs: [decide], workdir: tasks/remote, start: ./start_job.sh, poll: {run: ./check_job.sh, interval: 60s}, timeout: 3h}]}`; of `{format: 1, name: w, steps: [{id: wipe, when: {param: full_refresh, equals: true}, run: uv run wipe.py}]}`; of `{format: 1, name: w, steps: [{id: publish, needs: [scrape], trigger: any_success, run: uv run publish.py}]}` | They fail with ``unknown field `start` ``, ``unknown field `when` `` and ``unknown field `trigger` `` | L3 | A |

L4 has no case of its own: case 35 shows that a name that is not in the table fails in the same way.

## JSON form

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 63 | None | `serde_json::to_string` of `read(MIN)`; of `read(T("description: d", "vars: [A]", "schedule: {cron: \"0 3 * * *\"}", "concurrency: {on_overlap: queue}", "defaults: {timeout: 600s}", "on_failure: [{secrets: [S], timeout: 1m, run: x, workdir: hooks}]", "notify: {recovered: [{run: ./y.sh}], mode: replace}", "params: {n: {default: 5, type: number}}"))`; of `read(T("concurrency: {}", "defaults: {retries: {}}", "notify: {}"))` | The three texts listed under “Case 63” | J1, J2, J4 | A |
| 64 | `w = read(EXAMPLE)` | `serde_json::from_str::<Workflow>(&serde_json::to_string(&w))`; `serde_json::to_string` of `w.steps[2]`, `w.steps[0]`, `w.params`, `w.defaults`, `w.schedule`, `w.concurrency`. The same round trip for `read(MIN)` and `read(VALID 6)` | A value equal to `w`; the six texts listed under “Case 64”; values equal to the originals | J1, J2, J3 | A |
| 65 | None | `serde_json::to_string` of `OnOverlap::Skip`, `OnOverlap::Queue`, `NotifyMode::Extend`, `NotifyMode::Replace`; `serde_json::from_str` of `"queue"` as `OnOverlap`, of `"replace"` as `NotifyMode`, of `"Queue"` as `OnOverlap`, of `""` as `NotifyMode` | `"skip"`, `"queue"`, `"extend"`, `"replace"`, with the quotes; `Queue`; `Replace`; two errors | J2, R9 | A |

### Case 63

```text
{"format":1,"name":"w","steps":[{"id":"a","run":"echo"}]}
```

```text
{"format":1,"name":"w","description":"d","vars":["A"],"params":{"n":{"type":"number","default":5}},"schedule":{"cron":"0 3 * * *"},"concurrency":{"on_overlap":"queue"},"defaults":{"timeout":"10m"},"steps":[{"id":"a","run":"echo"}],"on_failure":[{"workdir":"hooks","run":"x","timeout":"1m","secrets":["S"]}],"notify":{"mode":"replace","recovered":[{"run":"./y.sh"}]}}
```

```text
{"format":1,"name":"w","concurrency":{},"defaults":{"retries":{}},"steps":[{"id":"a","run":"echo"}],"notify":{}}
```

### Case 64

```text
{"id":"scrape","needs":["decide"],"workdir":"tasks/agent","run":"npx scrape-agent","timeout":"30m","retries":{"attempts":1},"grace":"2m","pool":"browsers","safe_to_restart":false}
```

```text
{"id":"fetch","workdir":"tasks/portal","run":"uv run fetch.py","secrets":["PORTAL_TOKEN"],"probe":"uv run fetch.py --check","check":{"file":"result.json","schema":"schemas/fetch.schema.json"}}
```

```text
{"full_refresh":{"type":"bool","default":false,"description":"Reload all data"},"region":{"type":"choice","choices":["eu","us"],"default":"eu"}}
```

```text
{"timeout":"10m","retries":{"attempts":3,"delay":"30s","backoff":2}}
```

```text
{"cron":"0 3 * * *","timezone":"Europe/Warsaw","enabled":true}
```

```text
{"max_runs":1,"on_overlap":"skip"}
```

## Schema

`schema` is `serde_json::to_value(workflow_schema()).unwrap()`. “Walk” means: visit every JSON object inside `schema`, at any depth.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 66 | None | Compare `schema` with `serde_json::to_value(schemars::schema_for!(Workflow))`; compare `workflow_schema()` with a second call | Equal; equal | S1 | A |
| 67 | `schema` | Read the root | `$schema` is `https://json-schema.org/draft/2020-12/schema`; `title` is `Workflow`; `type` is `object`; `additionalProperties` is `false`; `required`, sorted, is `format`, `name`, `steps`; the keys of `properties`, sorted, are `always`, `concurrency`, `defaults`, `description`, `format`, `name`, `notify`, `on_failure`, `on_success`, `params`, `schedule`, `steps`, `vars` | S1, S2 | A |
| 68 | `schema` | Read `properties.format`; the keys of `$defs`; the properties `max_runs` of `$defs.Concurrency` and `attempts` and `backoff` of `$defs.Retries`; `properties.params`. For each of `OnOverlap`, `NotifyMode`, `ParamType`: validate values against `{"$ref": "#/$defs/<Name>", "$defs": <the $defs of schema>}` | `format` has `type` `integer`, `minimum` 1 and `maximum` 1. `$defs` has exactly the thirteen keys of S4. The three properties have `minimum` 1 and `maximum` 4294967295. `params` has `type` `object`, `additionalProperties` `false`, and `patternProperties` with the one key `^[a-z][a-z0-9_]{0,63}$`. `OnOverlap` accepts `"skip"` and `"queue"`; `NotifyMode` accepts `"extend"` and `"replace"`; `ParamType` accepts `"string"`, `"number"`, `"bool"` and `"choice"`; each rejects `""`, `"Skip"`, `"boolean"`, `"wait"` and the number `1` | S3, S4, S5, S9, S10 | A |
| 69 | `schema` | Walk. For every object that has a key `properties` whose value is an object: read `additionalProperties`, and for every property its name and its `description` | There are ten such objects and 48 properties in all. Every one of the ten has `additionalProperties` equal to `false`. Every property has a `description` that is a string with a character that is not white space. `later_field(name)` is `None` for every property name | S5, S6, S8 | A |
| 70 | `schema` | Read `description` of the root and of every entry of `$defs` | Each is a string with a character that is not white space | S6 | A |
| 71 | `schema` | Walk and collect every `$ref`; write `schema` as compact JSON text and count `http://` and `https://` | Every `$ref` starts with `#/$defs/`. `http://` does not occur, and `https://` occurs once | S7 | A |
| 72 | None | For each document of `VALID`: `read`, validate its JSON value, and validate `serde_json::to_value` of the workflow that was read | Seventeen documents; each reads, each passes the schema, and the JSON form of each passes the schema. On a failure the test prints the document and the errors of `iter_errors` | S11 | A |
| 73 | None | For each document of `INVALID`: `read`, and validate its JSON value | Sixty-three documents; each fails to read, each has a JSON value, and none passes the schema | S11 | A |
| 74 | None | `read` and validate the JSON value of: (a) `{format: 1, name: w, steps: [{id: 123, run: echo}]}`, `{format: 1, name: w, steps: [{id: a, run: true}]}`, `{format: 1, name: 2026, steps: []}`; (b) `{format: 1.0, name: w, steps: []}`, `{format: 1, name: w, steps: [], concurrency: {max_runs: 2.0}}`; (c) `{format: 1, name: w, steps: [{id: a, run: x, timeout: 18446744073709551616s}]}` | (a) each reads and does not pass the schema; (b) and (c) each fails to read and passes the schema | S12, rows a to c | A |

## No panic

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 75 | The inputs: the empty string; one NUL character; 10 000 times `a`; 10 000 times `A`; 65 times `é`; `𝟙𝟘m`; `A` followed by a line feed; `a` followed by a line feed; `{`; `}`; `[`; `:`; `-` followed by a space; `?` followed by a space; `&a *a`; `!!binary x`; 200 times `[`, then `1`, then 200 times `]`; the character U+FEFF; one tab | For each input: `new` and `parse` of the four name types; `later_field`; `serde_saphyr::from_str` as `Workflow` and as `ParamValue`; `serde_json::from_str` as `Workflow` and as `ParamValue`; `check_value(&text(input))` on a `choice` definition whose one choice is the input; the `Display` text of `NotAChoice { value: input, choices: [input] }` and of `WrongType { expected: Bool, value: text(input) }` | Every call returns. Both `Workflow` readers return `Err` for every input. For the first three inputs and for 65 times `é`, `ParamName`, `VarName` and `SecretName` return `Err` | G3 | A |

## Developer, commands and review

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 76 | Every ASCII character `c`, codes 0 to 127 | For each of the four name types: `new` of `c` alone, and `new` of a valid first character (`a`, or `A` for `VarName` and `SecretName`) followed by `c` | `PoolName`: alone `Ok` exactly for `a` to `z` and `0` to `9`; in second place also for `_` and `-`. `ParamName`: alone exactly for `a` to `z`; in second place also for `0` to `9` and `_`. `VarName` and `SecretName`: alone exactly for `A` to `Z`; in second place also for `0` to `9` and `_` | N1, N2, N4 | U |
| 77 | The task worktree, on the task branch | `scripts/check.sh` | It exits with 0 | Sections 7, 8 | C |
| 78 | The same | `cargo build --workspace --locked 2>&1 \| grep -c "unused"` | It prints 0 | Section 7 | C |
| 79 | The same | `cargo tree -p pero-contracts -e normal --prefix none \| grep -c -E '^(tokio\|jsonschema\|serde-saphyr) '` | It prints 0 | Section 7 | C |
| 80 | The local diff | Read which files changed, the diff of `crates/pero-contracts/Cargo.toml` and of `tests/acceptance/Cargo.toml` | Only the files of section 8 changed. The manifest of `pero-contracts` differs by the one moved line of section 7; the manifest of the acceptance crate by the one added line. `src/lib.rs`, the base files, `src/state/**`, `src/api/**`, the root `Cargo.toml` and `CLAUDE.md` are unchanged | Sections 7, 8 | R |
| 81 | The local diff | Read `src/workflow/**` | No `#[serde(flatten)]`, `#[serde(untagged)]` or `#[serde(tag = …)]`. Each of the ten file types has `#[serde(deny_unknown_fields)]`. Field types, field names and field order are those of section 5. Every public item has a documentation comment, and those of the file types say what a field means and what happens when it is absent, in agreement with section 3. The schema is not edited after `schemars` generated it | Section 4, D3, D13, S6 | R |

## Coverage

| Statements | Cases |
| --- | --- |
| G1 | 1, 2 |
| G2 | 3 |
| G3 | 58, 75 |
| G4 | 33, 37 |
| N1 | 4, 5, 76 |
| N2, N3 | 6, 7, 8, 76 |
| N4 | 10, 11, 12, 76 |
| N5 | 4, 6, 10, 14 |
| N6 | 15 |
| N7 | 16 |
| N8 | 17 |
| N9 | 9, 13 |
| P1 | 18 |
| P2, P3 | 19, 21, 22, 24, 25, 26 |
| P4 | 20 |
| P5 | 22, 23, 24, 32 |
| P6 | 27, 28, 29, 47 |
| P7 | 30 |
| P8 | 31 |
| P9 | 32 |
| R1, R2 | 33, 34 |
| R3 | 35 |
| R4 | 36 |
| R5 | 37 |
| R6 | 38 |
| R7 | 39 |
| R8 | 40 |
| R9 | 41, 65 |
| R10 | 42 |
| R11 | 32, 43 |
| R12 | 44 |
| R13 | 45 |
| R14 | 47 |
| R15 | 46 |
| Y1 to Y4 | 48 to 52 |
| E1 to E8 | 53 to 58 |
| L1, L2 | 59, 60 |
| L3 | 61, 62 |
| L4 | 35 |
| J1 to J4 | 63, 64, 65 |
| S1, S2 | 66, 67 |
| S3, S4, S9, S10 | 68 |
| S5 | 68, 69 |
| S6 | 69, 70 |
| S7 | 71 |
| S8 | 69 |
| S11 | 47, 61, 72, 73 |
| S12 | 74; row d has no case |
| Sections 4, 7 and 8 | 2, 77 to 81 |
