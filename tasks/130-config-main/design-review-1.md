Verdict: changes requested

# 130-config-main: design review 1

Reviewed at 308160f: `spec.md`, `test-cases.md`, `notes.md` and the section `## 130-config-main` of `docs/open-questions.md`, against `docs/concept.md`, `CLAUDE.md`, the specification, the code and the frozen tests of 020, the code of `pero-contracts` and `pero-platform` on this branch, and the specification of 016 on main.

Open: 0 P0, 0 P1, 1 P2, 9 P3.

The shape of the design holds: a library with two loads, the environment as a value, strict reading of the file and of the variables, typed errors that name the value and its place, no new dependency. The one blocking finding is a gap in the check of the roots, and it is resolved by one statement, one assumption and a changed test case. The default place of the socket stays as designed (point 1 below).

## Answers to the points of the main session

1. **The default socket `<data root>/pero.sock`: keep the design.**
   - The concept names the socket path as a setting and says nowhere where the socket lives. It says that the daemon writes only into the data root. With this default the daemon creates nothing outside the data root and its parent folders; with `<home>/.pero.sock` the default itself would be an exception to the rule.
   - No frozen test of 020 fixes the order. Cases 6 and 8 (`binary.rs`) fail before a setting is read. Case 10 needs the data root to be a folder after the first answer. Case 30 starts its second daemon with a data root that exists. Every sandbox has its socket outside the data root (H4). Only the unit cases 71 and 82 fix the order of the stub; they are in `crates/pero/src/tests.rs` and move with 300.
   - What decision D14 of 020 wants is kept. Creating the empty folder of the data root is not writing into it: a second daemon with the same settings changes nothing and fails at the bind, before it writes a file.
   - Other users. To reach the socket a user needs search permission on every folder above it, so a socket in the data root opens the data root to them. That is right for the default, which is one user in the home folder, and the note for 150 and 232 already sends the socket of a shared daemon outside the data root. `<home>/.pero.sock` is no better here: the home folder would need the same permission.
   - What the alternative would give: a client of the same user finds the daemon also when the daemon got its data root from a variable or a file that the client does not see. That does not outweigh the points above; `pero install` writes the socket into the file.
   - Asked of the board: a note for 300, which owns `daemon.rs`, and for 150: the daemon creates the folder of the data root, with nothing in it, and then binds. Step 3 of statement D2 of 020 (“the data root is not created”) and its unit cases 71 and 82 change there.
2. **Unknown `PERO_DAEMON_` variables are errors: sound.** `PERO_TEST_CLOCK` and `PERO_ACCEPTANCE_CANARY` are outside the prefix, and case 34 keeps them harmless; the seven variables of a sandbox (020, H5) pass. No code and no test in the repository sets another name with the prefix. A later task adds a row of `SETTINGS`, and T1 with case 4 holds the naming for every row. For a stale variable in a service, refusing to start is right: the line names the variable, and the other choice leaves the daemon on other folders than the person thinks. Every command that loads the configuration refuses, the daemon and each client command (D7, C1); `--help`, `--version` and a wrong usage do not (020, M3), and `pero wrapper` loads nothing. It is strict for a client; it contradicts nothing and is recorded (A5, A6). Finding 10 asks to name it for the person.
3. **The file from `--config`, then `PERO_CONFIG`, no usual place: consistent with the concept**, which names exactly these two. `PERO_CONFIG` outside the prefix is consistent too: the concept names the variable so, and the prefix is for “the setting name”, which the path of the file is not. The daemon passes it to no wrapper and no step. For 232 the service names the file with `--config`; finding 9 asks one sentence about where the option stands. The cost stays with the person, as the designer wrote: a client in another shell does not find a daemon whose socket is not the default.
4. **No retention by default: agreed as an assumption (A9).** The concept names the three rules and no numbers. The daily run of the built-in prune workflow then deletes nothing until a rule is set. The note for the person is there. Finding 8 is about two smaller points.
5. **`Config` and `ClientConfig`: sound.** Measured with the prototype of the designer: one load of the file FULL takes about 50 microseconds in a debug build, with one read of one file. The environment is a value (D2, E1, E3), cases 7 and 55 hold a load to it, and W4 holds the crate to it for 131 and 132 as well. A client still reads and checks the whole file; that is D7, and it costs nothing that matters.
6. **The two questions that are passed on.**
   - **The access mapping and the administrators: a new task, `133-config-access`, in the crate `pero-config`, which depends on 131 and 140.** It adds the key for access to the space file that 131 defines and the key for the administrators to the main file, and returns them as plain data with `AccessLevel` and `SpaceName` of the contracts. It comes after 140 so that the keys carry the model that 140 designs: how a user and a group are written, and which levels there are. **140 needs no new dependency.** It keeps 020 and 014, reads no file, and takes the mapping as a value when its implementation is built; it also says what holds with no mapping at all, which the frozen tests of 020 need (its note for 140 and 300). 300 gets 133 and hands the data over. Not 131: it is already the largest task of the crate, it runs before 140 has a model, and 132 shows the pattern of a later task that adds its key to the space file. Until 133 a space file with an access key is refused, which is right.
   - **`pero prune` as a step: 230 with 231, and nothing changes in 130.** 230 says which variables of a step carry the data root and the three rules to the command, and 231 makes the system space supply them, as values that the daemon resolved. Not `PERO_CONFIG` and not `PERO_DAEMON_` variables: the concept keeps these from steps, and a step would not have the variables of the daemon itself, so the command could work on another data root than the daemon. Run by hand, `pero prune` calls `Config::load`, as D1 foresees. If 230 needs the checks of V4 and V5 for a text, that is a small task for this crate.
7. **Validation.** Every setting has its key, its variable, its default and its rule (5.1, V2 to V6), and an error names the value and its place, the file with line and column or the variable; no setting of this task is a secret. Roots are absolute and UTF-8, nothing is asked of the file system, so a root need not exist. Two gaps: finding 1 (the socket against the roots) and finding 3 (`..` and links).
8. **Test cases.** Every statement has a case and every case names its statements; the kinds are right, and a source scan as kind A has the precedent of 014. The 55 cases can be written from the specification and the conventions alone. The expected values hold: the 22 tests of the designer’s prototype pass again, and the lines of case 24 and the places of cases 21 to 23 were checked once more with inputs of this review. Findings 4 and 5 are about two sentences.
9. **Size: fits one pull request.** One crate, about 500 lines of product code. The acceptance tests will be nearer 1 500 lines than the 900 of the estimate, which is still well below what the loop has reviewed in one session.

## Findings

### 1. P2: the socket may lie in the roots that the daemon only reads, and a test case freezes it

- **Where:** O2, D8, D10, assumptions A3 and A8; test case 41, the last load (the socket `/s` with the spaces root `/s`). Concept, “Layout on disk and configuration” (“the daemon writes only into the data root”; the spaces root: “The daemon only reads this root”). `CLAUDE.md`, “Design rules” (the same rule) and “Source of truth” (an assumption is recorded). 020, statement D6.
- **What is wrong:** the daemon creates the socket file. D8 puts the default into the data root for this rule, and D10 keeps the data root apart from the other two roots for it. O2 then lets the socket lie anywhere, and case 41 requires `Config::load` to accept a socket whose path is the spaces root itself. So the specification accepts a setting with which the daemon creates a file in the spaces root or in the apps root, and one that cannot work at all, because one path is a folder and the socket; and a frozen test would require that. A socket outside the data root is a needed exception to the letter of the rule (several users, the length of the path). 020 has it only as a clause of its D6, whose next sentence says that the daemon changes nothing in the spaces root and in the apps root. No assumption of this task says how far the exception goes.
- **What resolves it:** a statement in “The roots”: `Config::load` refuses a socket, set or default, that is one of the three roots or lies inside the spaces root or the apps root, by the comparison of O1, with an error that names the socket, the setting and its value, and with its place in G1. The last load of case 41 changes, and cases for the refusals are added. An assumption in `docs/open-questions.md`: the socket is the one file that the daemon creates outside the data root when the setting says so, and it never lies in the two roots that the daemon only reads. If there is a reason to allow such a socket that this review did not see, the assumption states it, and case 41 at least drops the socket that is a root.

### 2. P3: the departure from the “Errors” decision is not recorded for the person

- **Where:** D15, `ConfigError::File`. `CLAUDE.md`, “Technical decisions”, “Errors” (the cause kept as `#[source]`). 013, assumption A3, is the precedent.
- **What is wrong:** the specification says openly that it departs from the letter, and the reason is good: the TOML reader’s error prints several lines, and a command fails with one (020, M5). `docs/open-questions.md` does not hold it, and that file is where the person sees such things.
- **What resolves it:** one entry under `## 130-config-main`, as 013 has for `ApiError`.

### 3. P3: the overlap check sees neither `..` nor links, and the notes do not pass the rule on

- **Where:** O1, A8; test case 42; the notes for 131 and 300.
- **What is wrong:** the check compares texts. `/srv/x/../pero` as the data root with the spaces root `/srv/pero/spaces` is accepted (case 42, second load), and `/srv/pero/data/../spaces` next to the data root `/srv/pero/data` is refused although the folders are neighbours (first load). A link hides any overlap; on macOS `/tmp` and `/private/tmp` are one folder. The assumption is recorded and honest, but the rule is then only kept for paths written plainly. 131 adds spaces with an explicit path and an apps root for a space, and its note does not say that the rule holds for them.
- **What resolves it:** consider refusing a `..` component in a root and in the socket, which makes the comparison of texts exact up to links. A sentence in the note for 300: once the folders exist, the start of the daemon compares their canonical paths. A sentence in the note for 131: the rules of “The roots” hold for a space with an explicit path and for an apps root of a space.

### 4. P3: which of several faults of the file is reported is not said

- **Where:** G1, step 2; F2, F3.
- **What is wrong:** for a file with two faults of F2 the reader reports the first in the order of the keys, not in the order of the file. Checked: `zzz = 1` on line 1 and `socket = 5` on line 2 give the fault of line 2; two unknown keys `zzz` and `aaa` give `aaa`. No test case holds two such faults, but nothing tells the acceptance test author not to write one.
- **What resolves it:** a sentence in G1 or F3: of several faults of step 2 it is not fixed which one is reported.

### 5. P3: “contains” or “starts with” for the message of an unknown key

- **Where:** F3 (“it contains `unknown field`”), section 7 (“F3 fixes only its start”), test case 21 (the text “starts with … `unknown field` …”).
- **What resolves it:** one of the two words in all three places. The reader’s message starts with it.

### 6. P3: the one-line rule has an exception that an escape would close

- **Where:** G5; `ConfigError::Read`, `FileNotUtf8`, `File`, `FilePathNotUtf8`, `UnknownVariable`. 020, statement M5.
- **What is wrong:** the path of the main file and the name of an unknown variable are written as they are, so a line feed in one of them gives a failure of two lines. `message` already has its control characters replaced.
- **What resolves it:** the same replacement, or the `{:?}` form, for these two texts; G5 then holds without its condition.

### 7. P3: the main file has no bound

- **Where:** P5, G4 (“no input makes a load panic”).
- **What is wrong:** `--config /dev/zero` reads until the memory is gone, and a named pipe never returns. Whoever names the file owns the daemon, so this is minor; G4 promises more than holds.
- **What resolves it:** a bound on the bytes read, with an error of its own, or a sentence that such a path is not covered.

### 8. P3: two loose ends of the retention settings

- **Where:** V5, R1, E1; section 5.1 (`keep_logs`); the notes for 110 and 230. Concept, “Daemon supervision” (“pero prune trims that file”).
- **What is wrong:** a variable cannot switch off a rule that the file sets: an empty value is not set, and zero is refused. And the log file of the daemon on macOS, which `pero prune` trims, has no rule here: `keep_logs` is defined as the step logs.
- **What resolves it:** a sentence for each: the first as a known limit, the second in the note for 230 and 232 (the bound of that file is theirs, a constant or a new row of the table).

### 9. P3: sentences missing in the notes for other tasks

- **Where:** section 10, the notes for 131, 232 and 300.
- **What is wrong and what resolves it:**
  - The names that the frozen tests use as unknown are passed to 131 only. 132, 133 and every later task of this crate must not define them either.
  - 232 writes `--config` into the service setup, and 300 defines the option. The note says where the option stands, before or after the command, or that it is accepted at both places.
  - `ClientConfig::log_level()` exists, and the setting is the level of the daemon’s own log. The note for 300 says what a client does with it: at `debug` a client would write more lines to standard error than the one that 020 M5 allows it.
  - `pero wrapper` loads no configuration; with the environment that the daemon gives it, a load would fail with `NoHome`.
  - The test that the note for 300 asks for uses a `HOME` in a temporary folder. The socket path then has about 90 bytes on macOS, close to the limit of 104; the harness keeps to 100 (020, H4). And the mode of the folder of the data root now decides who reaches the default socket; that is for 110 and 300 to fix.

### 10. P3: two strict choices are not among the notes for the person

- **Where:** A5, A6; the three notes for the person in `docs/open-questions.md`.
- **What is wrong:** every command of `pero` fails on a stale `PERO_DAEMON_` variable and on a fault of the main file in a setting that the command does not use. Both are sound and recorded as assumptions, but they shape what a person meets every day, and the three existing notes show that such choices are named.
- **What resolves it:** a fourth note for the person.

## For the person

Decisions of this design that the concept leaves open and that the acceptance tests will freeze. Each can be changed later only through a reviewed change of the tests.

- No usual place for the main file (A1, case 17).
- No retention by default (A9, case 5).
- The default socket in the data root, and with it the changed order of the start of the daemon (A3; point 1 above).
- Unknown `PERO_DAEMON_` variables stop every command (A5, A6, case 33).
- Without a usable `HOME` the three roots have no default (A2, case 7).

## Checked and sound

- The five names of 020 keep their names and meaning; a sandbox of 020 loads without `HOME` (case 10); no frozen test of 020 meets a changed behaviour before 300.
- `StepLoad::limit` is a `u32` in 016 on main, as D12 assumes; its examples use the limit 8.
- `Duration::from_str` and the texts of `DurationError` are as V5 and case 31 use them.
- No package is new: `toml` 1.2.3 with `serde_spanned` is in `Cargo.lock` already.
- G4 against deep nesting: the reader stops at a depth of about 80 with an error, for arrays, inline tables and dotted keys, also at a depth of a million.
- Nothing of a later wave is built; the keys and variables of the port, TLS, tokens and the heartbeat are refused.

## How this was checked

A scratch crate, `target/review-probe-130/` in the task worktree, which depends on the prototype of the designer in `target/design-probe-130/` and changes nothing there. It ran the 22 tests of the prototype, 41 inputs of this review for places and messages, the depth checks, and the timing of point 5. Its tests write only into temporary folders that they remove. Both folders are below `target/`, are ignored by git and go with the next `cargo clean` in the worktree. Nothing was left outside the worktree.
